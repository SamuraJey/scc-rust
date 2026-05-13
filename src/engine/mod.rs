use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use regex::Regex;

use crate::count;
use crate::format;
use crate::language;
use crate::model::FileStats;

#[derive(Debug, Clone)]
struct RunConfig {
    paths: Vec<String>,
    format: String,
    sort_by: String,
    character: bool,
    percent: bool,
    no_cocomo: bool,
    sloccount_format: bool,
    avg_wage: i64,
    overhead: f64,
    eaf: f64,
    cocomo_project_type: String,
    currency_symbol: String,
    no_size: bool,
    size_unit: String,
    no_hborder: bool,
    ci: bool,
    debug: bool,
    trace: bool,
    verbose: bool,
    by_file: bool,
    no_complexity: bool,
    output: Option<String>,
    format_multi: Option<String>,
    sql_project: Option<String>,
    locomo: bool,
    cost_comparison: bool,
    locomo_preset: String,
    locomo_review: f64,
    locomo_config: String,
    locomo_input_price: Option<f64>,
    locomo_output_price: Option<f64>,
    locomo_tps: Option<f64>,
    locomo_cycles: Option<f64>,
    languages: bool,
    include_ext: HashSet<String>,
    exclude_ext: HashSet<String>,
    count_as: HashMap<String, String>,
    remap_unknown: Vec<(String, String)>,
    remap_all: Vec<(String, String)>,
    exclude_file: HashSet<String>,
    exclude_dir: HashSet<String>,
    not_match: Vec<Regex>,
    no_large: bool,
    large_line_count: i64,
    large_byte_count: i64,
    include_symlinks: bool,
    binary: bool,
    count_ignore: bool,
    use_ignore: bool,
    use_gitignore: bool,
    use_scc_ignore: bool,
    use_gitmodule: bool,
    no_duplicates: bool,
    uloc: bool,
    dryness: bool,
    detect_generated: bool,
    detect_minified: bool,
    ignore_generated: bool,
    ignore_minified: bool,
    generated_markers: Vec<String>,
    min_gen_line_length: i64,
    file_process_job_workers: usize,
    directory_walker_job_workers: usize,
    file_process_job_workers_set: bool,
    directory_walker_job_workers_set: bool,
    file_list_queue_size: usize,
    file_summary_job_queue_size: usize,
}

#[derive(Debug, Clone)]
struct IgnoreRule {
    base: PathBuf,
    pattern: String,
    negated: bool,
    directory_only: bool,
    anchored: bool,
    has_slash: bool,
    has_wildcard: bool,
}

#[derive(Debug, Clone, Default)]
struct IgnoreRules {
    rules: Vec<IgnoreRule>,
    exact_file: HashMap<String, Vec<usize>>,
    wildcard_file: Vec<usize>,
    unanchored_file_negations: Vec<usize>,
    path_or_dir: Vec<usize>,
    has_directory_rules: bool,
}

#[derive(Debug, Clone)]
struct WalkItem {
    path: PathBuf,
    rules: Arc<IgnoreRules>,
}

#[derive(Debug)]
struct WalkShared {
    stack: Vec<WalkItem>,
    pending: usize,
    error: Option<String>,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            paths: vec![".".to_string()],
            format: "tabular".to_string(),
            sort_by: String::new(),
            character: false,
            percent: false,
            no_cocomo: false,
            sloccount_format: false,
            avg_wage: 56_286,
            overhead: 2.4,
            eaf: 1.0,
            cocomo_project_type: "organic".to_string(),
            currency_symbol: "$".to_string(),
            no_size: false,
            size_unit: "si".to_string(),
            no_hborder: false,
            ci: false,
            debug: false,
            trace: false,
            verbose: false,
            by_file: false,
            no_complexity: false,
            output: None,
            format_multi: None,
            sql_project: None,
            locomo: false,
            cost_comparison: false,
            locomo_preset: "medium".to_string(),
            locomo_review: 0.01,
            locomo_config: String::new(),
            locomo_input_price: None,
            locomo_output_price: None,
            locomo_tps: None,
            locomo_cycles: None,
            languages: false,
            include_ext: HashSet::new(),
            exclude_ext: HashSet::new(),
            count_as: HashMap::new(),
            remap_unknown: Vec::new(),
            remap_all: Vec::new(),
            exclude_file: [
                "package-lock.json",
                "Cargo.lock",
                "yarn.lock",
                "pubspec.lock",
                "Podfile.lock",
                "pnpm-lock.yaml",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            exclude_dir: [".git", ".hg", ".svn"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            not_match: Vec::new(),
            no_large: false,
            large_line_count: 40_000,
            large_byte_count: 1_000_000,
            include_symlinks: false,
            binary: false,
            count_ignore: false,
            use_ignore: true,
            use_gitignore: true,
            use_scc_ignore: true,
            use_gitmodule: true,
            no_duplicates: false,
            uloc: false,
            dryness: false,
            detect_generated: false,
            detect_minified: false,
            ignore_generated: false,
            ignore_minified: false,
            generated_markers: vec!["do not edit".to_string(), "<auto-generated />".to_string()],
            min_gen_line_length: 255,
            file_process_job_workers: default_worker_count(),
            directory_walker_job_workers: default_worker_count(),
            file_process_job_workers_set: false,
            directory_walker_job_workers_set: false,
            file_list_queue_size: 10_000,
            file_summary_job_queue_size: 10_000,
        }
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let run_start = Instant::now();
    let config = parse_config(args)?;
    emit_startup_diagnostics(&config);
    if config.languages {
        print!("{}", language::render_languages());
        return Ok(());
    }
    let candidates = collect_all_paths(&config)?;
    let read_start = Instant::now();
    let mut stats = process_candidates(candidates, &config)?;
    if config.debug {
        debug_log(format!(
            "milliseconds reading files into memory: {}",
            read_start.elapsed().as_millis()
        ));
    }
    if config.no_duplicates {
        remove_duplicate_files(&mut stats);
    }
    if needs_file_paths(&config) {
        stats.sort_by(|a, b| a.language.cmp(&b.language).then(a.path.cmp(&b.path)));
    }
    if let Some(spec) = &config.format_multi {
        if !spec.is_empty() {
            write_format_multi(spec, &stats, &config, run_start)?;
            return Ok(());
        }
    }
    let format_start = Instant::now();
    let rendered = format::render(
        &stats,
        &config.format,
        &config.sort_by,
        render_options(&config, run_start.elapsed().as_secs_f64()),
    )?;
    if config.debug {
        debug_log(format!(
            "milliseconds to build formatted string: {}",
            format_start.elapsed().as_millis()
        ));
    }
    write_output(&rendered, config.output.as_deref())
}

fn default_worker_count() -> usize {
    thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .max(1)
}

fn effective_directory_walker_workers(config: &RunConfig) -> usize {
    if !config.include_ext.is_empty() && !config.directory_walker_job_workers_set {
        config.directory_walker_job_workers.clamp(1, 12)
    } else {
        config.directory_walker_job_workers.max(1)
    }
}

fn effective_file_process_workers(config: &RunConfig, path_count: usize) -> usize {
    if !config.file_process_job_workers_set && config.file_process_job_workers > 0 {
        if !config.include_ext.is_empty() {
            config.file_process_job_workers.min(12)
        } else if config.format == "json" && path_count < 3_000 {
            config.file_process_job_workers.min(16)
        } else if path_count < 3_000 {
            config.file_process_job_workers.min(12)
        } else {
            config.file_process_job_workers
        }
    } else {
        config.file_process_job_workers
    }
}

fn emit_startup_diagnostics(config: &RunConfig) {
    if config.debug {
        debug_log(format!(
            "Path Deny List: {}",
            display_sorted_set(&config.exclude_dir)
        ));
        debug_log(format!("Sort By: {}", sort_label(&config.sort_by)));
        debug_log(format!(
            "White List: {}",
            display_sorted_set(&config.include_ext)
        ));
        debug_log(format!("Files Output: {}", config.by_file));
        debug_log(format!("Verbose: {}", config.verbose));
        debug_log(format!("Duplicates Detection: {}", config.no_duplicates));
        debug_log(format!("Complexity Calculation: {}", !config.no_complexity));
        debug_log(format!("Wide: {}", config.format == "wide"));
        debug_log(format!("Average Wage: {}", config.avg_wage));
        debug_log(format!("Cocomo: {}", !config.no_cocomo));
        debug_log(format!("Locomo: {}", config.locomo));
        debug_log(format!(
            "Minified/Generated Detection: {}/{}",
            config.detect_minified, config.detect_generated
        ));
        debug_log(format!(
            "Ignore Minified/Generated: {}/{}",
            config.ignore_minified, config.ignore_generated
        ));
        debug_log(format!("IncludeSymLinks: {}", config.include_symlinks));
        debug_log(format!("Uloc: {}", config.uloc));
        debug_log(format!("Dryness: {}", config.dryness));
        debug_log(format!("NumCPU: {}", default_worker_count()));
        debug_log(format!("SortBy: {}", sort_label(&config.sort_by)));
        debug_log(format!(
            "PathDenyList: {}",
            display_sorted_set(&config.exclude_dir)
        ));
    }
    if config.trace {
        trace_log("nanoseconds build extension to language: 0");
        trace_log("configured to lazy load language features");
    }
}

fn sort_label(sort_by: &str) -> &str {
    if sort_by.is_empty() {
        "files"
    } else {
        sort_by
    }
}

fn display_sorted_set(set: &HashSet<String>) -> String {
    let mut values = set.iter().map(String::as_str).collect::<Vec<_>>();
    values.sort_unstable();
    format!("[{}]", values.join(" "))
}

fn debug_log(message: impl AsRef<str>) {
    println!("DEBUG {}: {}", timestamp_utc(), message.as_ref());
}

fn trace_log(message: impl AsRef<str>) {
    println!("TRACE {}: {}", timestamp_utc(), message.as_ref());
}

fn error_log(message: impl AsRef<str>) {
    eprintln!("ERROR {}: {}", timestamp_utc(), message.as_ref());
}

fn original_regex_error(pattern: &str, fallback: &str) -> String {
    if has_unclosed_bracket(pattern) {
        format!("error parsing regexp: missing closing ]: `{pattern}`")
    } else {
        format!("error parsing regexp: {fallback}")
    }
}

fn has_unclosed_bracket(pattern: &str) -> bool {
    let mut escaped = false;
    let mut open = false;
    for ch in pattern.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '[' if !open => open = true,
            ']' if open => open = false,
            _ => {}
        }
    }
    open
}

fn timestamp_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_date_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn sql_timestamp_utc() -> String {
    timestamp_utc().trim_end_matches('Z').replace('T', " ")
}

fn civil_date_from_days(days_since_unix_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_unix_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_piece = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_piece + 2) / 5 + 1;
    let month = month_piece + if month_piece < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year as i32, month as u32, day as u32)
}

fn parse_config(args: &[String]) -> Result<RunConfig, String> {
    let mut cfg = RunConfig::default();
    cfg.paths.clear();
    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-f" | "--format" => {
                cfg.format = need_value(args, i, arg)?.to_ascii_lowercase();
                i += 2;
                continue;
            }
            "-o" | "--output" => {
                cfg.output = Some(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "-s" | "--sort" => {
                cfg.sort_by = need_value(args, i, arg)?.to_ascii_lowercase();
                i += 2;
                continue;
            }
            "--format-multi" => {
                cfg.format_multi = Some(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--sql-project" => {
                cfg.sql_project = Some(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--by-file" => cfg.by_file = true,
            "--debug" => cfg.debug = true,
            "-t" | "--trace" => cfg.trace = true,
            "-v" | "--verbose" => cfg.verbose = true,
            "-m" | "--character" => cfg.character = true,
            "-p" | "--percent" => cfg.percent = true,
            "--ci" => cfg.ci = true,
            "-w" | "--wide" => cfg.format = "wide".to_string(),
            "--no-cocomo" => cfg.no_cocomo = true,
            "--sloccount-format" => cfg.sloccount_format = true,
            "--avg-wage" => {
                cfg.avg_wage = parse_i64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--overhead" => {
                cfg.overhead = parse_f64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--eaf" => {
                cfg.eaf = parse_f64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--cocomo-project-type" => {
                cfg.cocomo_project_type = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "--currency-symbol" => {
                cfg.currency_symbol = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "--locomo" => cfg.locomo = true,
            "--cost-comparison" => cfg.cost_comparison = true,
            "--locomo-preset" => {
                cfg.locomo_preset = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "--locomo-review" => {
                cfg.locomo_review = parse_f64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--locomo-config" => {
                cfg.locomo_config = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "--locomo-input-price" => {
                cfg.locomo_input_price = Some(parse_f64(args, i, arg)?);
                i += 2;
                continue;
            }
            "--locomo-output-price" => {
                cfg.locomo_output_price = Some(parse_f64(args, i, arg)?);
                i += 2;
                continue;
            }
            "--locomo-tps" => {
                cfg.locomo_tps = Some(parse_f64(args, i, arg)?);
                i += 2;
                continue;
            }
            "--locomo-cycles" => {
                cfg.locomo_cycles = Some(parse_f64(args, i, arg)?);
                i += 2;
                continue;
            }
            "--no-size" => cfg.no_size = true,
            "--size-unit" => {
                cfg.size_unit = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "--no-hborder" => cfg.no_hborder = true,
            "--include-symlinks" => cfg.include_symlinks = true,
            "--binary" => cfg.binary = true,
            "--count-ignore" => cfg.count_ignore = true,
            "--no-ignore" => cfg.use_ignore = false,
            "--no-gitignore" => cfg.use_gitignore = false,
            "--no-scc-ignore" => cfg.use_scc_ignore = false,
            "--no-gitmodule" => cfg.use_gitmodule = false,
            "-d" | "--no-duplicates" => cfg.no_duplicates = true,
            "-z" | "--min-gen" => {
                cfg.detect_generated = true;
                cfg.detect_minified = true;
            }
            "--gen" => cfg.detect_generated = true,
            "--min" => cfg.detect_minified = true,
            "--no-gen" => {
                cfg.detect_generated = true;
                cfg.ignore_generated = true;
            }
            "--no-min" => {
                cfg.detect_minified = true;
                cfg.ignore_minified = true;
            }
            "--no-min-gen" => {
                cfg.detect_generated = true;
                cfg.detect_minified = true;
                cfg.ignore_generated = true;
                cfg.ignore_minified = true;
            }
            "--generated-markers" => {
                cfg.generated_markers = need_value(args, i, arg)?
                    .split(',')
                    .map(|item| item.trim().to_ascii_lowercase())
                    .filter(|item| !item.is_empty())
                    .collect();
                i += 2;
                continue;
            }
            "--min-gen-line-length" => {
                cfg.min_gen_line_length = parse_i64(args, i, arg)?;
                i += 2;
                continue;
            }
            "-u" | "--uloc" => cfg.uloc = true,
            "-a" | "--dryness" => {
                cfg.dryness = true;
                cfg.uloc = true;
            }
            "-c" | "--no-complexity" => cfg.no_complexity = true,
            "-l" | "--languages" => cfg.languages = true,
            "-i" | "--include-ext" => {
                extend_ext_set(&mut cfg.include_ext, &need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "-x" | "--exclude-ext" => {
                extend_ext_set(&mut cfg.exclude_ext, &need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--count-as" => {
                parse_count_as(&mut cfg.count_as, &need_value(args, i, arg)?)?;
                i += 2;
                continue;
            }
            "--remap-unknown" => {
                parse_remap_rules(&mut cfg.remap_unknown, &need_value(args, i, arg)?)?;
                i += 2;
                continue;
            }
            "--remap-all" => {
                parse_remap_rules(&mut cfg.remap_all, &need_value(args, i, arg)?)?;
                i += 2;
                continue;
            }
            "-n" | "--exclude-file" => {
                extend_name_set(&mut cfg.exclude_file, &need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--exclude-dir" => {
                extend_name_set(&mut cfg.exclude_dir, &need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "-M" | "--not-match" => {
                let pattern = need_value(args, i, arg)?;
                match Regex::new(&pattern) {
                    Ok(regex) => cfg.not_match.push(regex),
                    Err(err) => error_log(original_regex_error(&pattern, &err.to_string())),
                }
                i += 2;
                continue;
            }
            "--no-large" => cfg.no_large = true,
            "--large-line-count" => {
                cfg.large_line_count = parse_i64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--large-byte-count" => {
                cfg.large_byte_count = parse_i64(args, i, arg)?;
                i += 2;
                continue;
            }
            "--file-process-job-workers" => {
                cfg.file_process_job_workers = parse_usize(args, i, arg)?;
                cfg.file_process_job_workers_set = true;
                i += 2;
                continue;
            }
            "--directory-walker-job-workers" => {
                cfg.directory_walker_job_workers = parse_usize(args, i, arg)?;
                cfg.directory_walker_job_workers_set = true;
                i += 2;
                continue;
            }
            "--file-list-queue-size" => {
                cfg.file_list_queue_size = parse_usize(args, i, arg)?;
                i += 2;
                continue;
            }
            "--file-summary-job-queue-size" => {
                cfg.file_summary_job_queue_size = parse_usize(args, i, arg)?;
                i += 2;
                continue;
            }
            "--file-gc-count" => {
                let _ = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            _ if arg.starts_with('-') => {}
            _ => cfg.paths.push(arg.clone()),
        }
        i += 1;
    }
    if cfg.paths.is_empty() {
        cfg.paths.push(".".to_string());
    }
    if cfg.cost_comparison {
        cfg.no_cocomo = false;
        cfg.locomo = true;
    }
    if cfg.locomo {
        cfg.no_complexity = false;
    }
    Ok(cfg)
}

fn need_value(args: &[String], index: usize, flag: &str) -> Result<String, String> {
    args.get(index + 1)
        .cloned()
        .ok_or_else(|| format!("Error: flag needs an argument: {flag}"))
}

fn parse_usize(args: &[String], index: usize, flag: &str) -> Result<usize, String> {
    need_value(args, index, flag)?
        .parse::<usize>()
        .map_err(|_| format!("invalid value for {flag}"))
}

fn parse_i64(args: &[String], index: usize, flag: &str) -> Result<i64, String> {
    need_value(args, index, flag)?
        .parse::<i64>()
        .map_err(|_| format!("invalid value for {flag}"))
}

fn parse_f64(args: &[String], index: usize, flag: &str) -> Result<f64, String> {
    need_value(args, index, flag)?
        .parse::<f64>()
        .map_err(|_| format!("invalid value for {flag}"))
}

fn extend_ext_set(set: &mut HashSet<String>, value: &str) {
    set.extend(
        value
            .split(',')
            .map(|item| item.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|item| !item.is_empty()),
    );
}

fn extend_name_set(set: &mut HashSet<String>, value: &str) {
    set.extend(
        value
            .split(',')
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty()),
    );
}

fn parse_count_as(map: &mut HashMap<String, String>, value: &str) -> Result<(), String> {
    for item in value.split(',').filter(|item| !item.trim().is_empty()) {
        let Some((ext, lang)) = item.split_once(':') else {
            continue;
        };
        let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        let lang = lang.trim().trim_matches('"').to_string();
        if ext.is_empty() || lang.is_empty() {
            continue;
        }
        map.insert(ext, lang);
    }
    Ok(())
}

fn parse_remap_rules(rules: &mut Vec<(String, String)>, value: &str) -> Result<(), String> {
    for item in split_remap_items(value) {
        let Some((needle, language)) = split_mapping_once(item) else {
            continue;
        };
        let needle = trim_mapping_part(needle);
        let language = trim_mapping_part(language);
        if needle.is_empty() || language.is_empty() {
            continue;
        }
        rules.push((needle.to_string(), language.to_string()));
    }
    Ok(())
}

fn split_mapping_once(value: &str) -> Option<(&str, &str)> {
    let mut quote = None::<char>;
    let mut escaped = false;
    for (index, ch) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        match quote {
            Some(current) if ch == current => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ':' => return Some((&value[..index], &value[index + ch.len_utf8()..])),
            None => {}
        }
    }
    None
}

fn split_remap_items(value: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut start = 0usize;
    let mut quote = None::<char>;
    let mut escaped = false;
    for (index, ch) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        match quote {
            Some(current) if ch == current => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ',' => {
                let item = value[start..index].trim();
                if !item.is_empty() {
                    items.push(item);
                }
                start = index + ch.len_utf8();
            }
            None => {}
        }
    }
    let item = value[start..].trim();
    if !item.is_empty() {
        items.push(item);
    }
    items
}

fn trim_mapping_part(value: &str) -> &str {
    value.trim().trim_matches('"').trim_matches('\'').trim()
}

impl IgnoreRules {
    fn add_rule(&mut self, rule: IgnoreRule) {
        let index = self.rules.len();
        if rule.directory_only {
            self.has_directory_rules = true;
        }
        if !rule.directory_only && !rule.anchored && !rule.has_slash {
            if rule.negated {
                self.unanchored_file_negations.push(index);
            }
            if rule.has_wildcard {
                self.wildcard_file.push(index);
            } else {
                self.exact_file
                    .entry(rule.pattern.clone())
                    .or_default()
                    .push(index);
            }
        } else {
            self.path_or_dir.push(index);
        }
        self.rules.push(rule);
    }
}

fn read_ignore_files_from_entries(
    dir: &Path,
    entries: &[fs::DirEntry],
    config: &RunConfig,
    parent: &Arc<IgnoreRules>,
) -> Arc<IgnoreRules> {
    if !config.use_gitignore
        && !config.use_ignore
        && !config.use_scc_ignore
        && !config.use_gitmodule
    {
        return Arc::clone(parent);
    }

    let mut rules = None::<IgnoreRules>;
    for (enabled, name) in [
        (config.use_gitignore, ".gitignore"),
        (config.use_ignore, ".ignore"),
        (config.use_scc_ignore, ".sccignore"),
    ] {
        if !enabled {
            continue;
        }
        let Some(entry) = entries
            .iter()
            .find(|entry| entry.file_name().to_str() == Some(name))
        else {
            continue;
        };
        if entry
            .file_type()
            .map(|file_type| !file_type.is_file())
            .unwrap_or(true)
        {
            continue;
        }
        let path = entry.path();
        let Ok(contents) = fs::read_to_string(path) else {
            continue;
        };
        for line in contents.lines() {
            if let Some(rule) = parse_ignore_rule(dir, line) {
                rules
                    .get_or_insert_with(|| (**parent).clone())
                    .add_rule(rule);
            }
        }
    }

    if config.use_gitmodule {
        if let Some(entry) = entries
            .iter()
            .find(|entry| entry.file_name().to_str() == Some(".gitmodules"))
        {
            if entry
                .file_type()
                .map(|file_type| file_type.is_file())
                .unwrap_or(false)
            {
                if let Ok(contents) = fs::read_to_string(entry.path()) {
                    for module_path in extract_gitmodule_paths(&contents) {
                        let Some(rule) = gitmodule_rule(dir, module_path) else {
                            continue;
                        };
                        rules
                            .get_or_insert_with(|| (**parent).clone())
                            .add_rule(rule);
                    }
                }
            }
        }
    }

    rules.map(Arc::new).unwrap_or_else(|| Arc::clone(parent))
}

fn extract_gitmodule_paths(contents: &str) -> impl Iterator<Item = &str> {
    contents.lines().filter_map(|line| {
        let trimmed_start = line.trim_start();
        let rest = trimmed_start.strip_prefix("path")?.trim_start();
        let value = rest.strip_prefix('=')?.trim();
        (!value.is_empty()).then_some(value)
    })
}

fn gitmodule_rule(base: &Path, module_path: &str) -> Option<IgnoreRule> {
    let pattern = module_path.trim().trim_matches('/').replace('\\', "/");
    if pattern.is_empty() {
        return None;
    }
    Some(IgnoreRule {
        base: base.to_path_buf(),
        has_slash: pattern.contains('/'),
        has_wildcard: has_ignore_wildcard(&pattern),
        pattern,
        negated: false,
        directory_only: true,
        anchored: false,
    })
}

fn parse_ignore_rule(base: &Path, line: &str) -> Option<IgnoreRule> {
    let line = trim_unescaped_trailing_spaces(line.trim_start());
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut pattern = unescape_ignore_pattern(line);
    let negated = pattern.starts_with('!');
    if negated {
        pattern = pattern[1..].trim().to_string();
    }
    let anchored = pattern.starts_with('/');
    pattern = pattern.trim_start_matches('/').to_string();
    let directory_only = pattern.ends_with('/');
    pattern = pattern.trim_end_matches('/').to_string();
    if pattern.is_empty() {
        return None;
    }
    let pattern = pattern.replace('\\', "/");
    Some(IgnoreRule {
        base: base.to_path_buf(),
        has_slash: pattern.contains('/'),
        has_wildcard: has_ignore_wildcard(&pattern),
        pattern,
        negated,
        directory_only,
        anchored,
    })
}

fn unescape_ignore_pattern(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else {
            out.push(ch);
        }
    }
    if escaped {
        out.push('\\');
    }
    out
}

fn trim_unescaped_trailing_spaces(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == b' ' {
        let mut backslashes = 0usize;
        let mut cursor = end - 1;
        while cursor > 0 && bytes[cursor - 1] == b'\\' {
            backslashes += 1;
            cursor -= 1;
        }
        if backslashes % 2 == 1 {
            break;
        }
        end -= 1;
    }
    &line[..end]
}

fn has_ignore_wildcard(pattern: &str) -> bool {
    pattern
        .bytes()
        .any(|byte| matches!(byte, b'*' | b'?' | b'['))
}

fn collect_all_paths(config: &RunConfig) -> Result<Vec<PathBuf>, String> {
    if effective_directory_walker_workers(config) <= 1 {
        let mut candidates = Vec::new();
        let rules = Arc::new(IgnoreRules::default());
        for path in &config.paths {
            collect_paths(Path::new(path), config, &rules, &mut candidates)?;
        }
        return Ok(candidates);
    }

    collect_paths_parallel(config)
}

fn collect_paths_parallel(config: &RunConfig) -> Result<Vec<PathBuf>, String> {
    let workers = effective_directory_walker_workers(config);
    let shared = Arc::new((
        Mutex::new(WalkShared {
            stack: config
                .paths
                .iter()
                .map(|path| WalkItem {
                    path: PathBuf::from(path),
                    rules: Arc::new(IgnoreRules::default()),
                })
                .collect::<Vec<WalkItem>>(),
            pending: config.paths.len(),
            error: None,
        }),
        Condvar::new(),
    ));
    let config = Arc::new(config.clone());
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let shared = Arc::clone(&shared);
        let config = Arc::clone(&config);
        handles.push(thread::spawn(move || -> Vec<PathBuf> {
            let mut local_output = Vec::new();
            loop {
                let item = {
                    let (lock, cvar) = &*shared;
                    let mut state = lock.lock().expect("path stack mutex poisoned");
                    loop {
                        if state.error.is_some() {
                            return local_output;
                        }
                        if let Some(item) = state.stack.pop() {
                            break Some(item);
                        }
                        if state.pending == 0 {
                            break None;
                        }
                        state = cvar.wait(state).expect("path stack mutex poisoned");
                    }
                };
                let Some(item) = item else {
                    break;
                };

                let result = collect_one_path_parallel(item, &config, &mut local_output);
                let (lock, cvar) = &*shared;
                let mut state = lock.lock().expect("path stack mutex poisoned");
                match result {
                    Ok(discovered) => {
                        if !discovered.is_empty() {
                            state.pending += discovered.len();
                            state.stack.extend(discovered);
                        }
                    }
                    Err(err) => {
                        state.error = Some(err);
                    }
                }
                state.pending = state.pending.saturating_sub(1);
                if state.pending == 0 || !state.stack.is_empty() || state.error.is_some() {
                    cvar.notify_all();
                }
            }
            local_output
        }));
    }

    let mut output = Vec::new();
    for handle in handles {
        let mut local = handle
            .join()
            .map_err(|_| "directory walker worker panicked".to_string())?;
        output.append(&mut local);
    }

    let (lock, _) = &*shared;
    if let Some(err) = lock.lock().expect("path stack mutex poisoned").error.take() {
        return Err(err);
    }

    Ok(output)
}

fn collect_one_path_parallel(
    item: WalkItem,
    config: &RunConfig,
    output: &mut Vec<PathBuf>,
) -> Result<Vec<WalkItem>, String> {
    let path = item.path;
    let metadata = fs::symlink_metadata(&path).map_err(|_| unreadable_path_error(&path))?;
    if metadata.file_type().is_symlink() {
        if !config.include_symlinks {
            return Ok(Vec::new());
        }
        let target_metadata = fs::metadata(&path)
            .map_err(|_| format!("No such file or directory '{}'.", path.display()))?;
        if target_metadata.is_dir() {
            return Ok(Vec::new());
        }
    }
    if metadata.is_dir() {
        let entries = fs::read_dir(&path)
            .map_err(|err| format!("{}: {}", path.display(), err))?
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        return Ok(collect_directory_entries(
            &path,
            entries,
            config,
            &item.rules,
            output,
        ));
    }
    if should_queue_file(&path, &metadata, config, &item.rules) {
        output.push(path);
    }
    Ok(Vec::new())
}

fn collect_paths(
    path: &Path,
    config: &RunConfig,
    rules: &Arc<IgnoreRules>,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|_| unreadable_path_error(path))?;
    if metadata.file_type().is_symlink() {
        if !config.include_symlinks {
            return Ok(());
        }
        let target_metadata = fs::metadata(path)
            .map_err(|_| format!("No such file or directory '{}'.", path.display()))?;
        if target_metadata.is_dir() {
            return Ok(());
        }
    }
    if metadata.is_dir() {
        let entries = fs::read_dir(path)
            .map_err(|err| format!("{}: {}", path.display(), err))?
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        let discovered = collect_directory_entries(path, entries, config, rules, out);
        for entry in discovered {
            collect_paths(&entry.path, config, &entry.rules, out)?;
        }
        return Ok(());
    }
    if should_queue_file(path, &metadata, config, rules) {
        out.push(path.to_path_buf());
    }
    Ok(())
}

fn collect_directory_entries(
    path: &Path,
    entries: Vec<fs::DirEntry>,
    config: &RunConfig,
    parent_rules: &Arc<IgnoreRules>,
    output: &mut Vec<PathBuf>,
) -> Vec<WalkItem> {
    let rules = read_ignore_files_from_entries(path, &entries, config, parent_rules);
    let has_directory_rules = rules.has_directory_rules;
    let mut discovered = Vec::new();
    for entry in entries {
        let child = entry.path();
        let file_type = entry.file_type().ok();
        let is_dir = file_type
            .as_ref()
            .map(fs::FileType::is_dir)
            .unwrap_or(false);
        if !should_consider_child(&child, is_dir && has_directory_rules, config, &rules) {
            continue;
        }
        if is_dir || file_type.is_none() {
            discovered.push(WalkItem {
                path: child,
                rules: Arc::clone(&rules),
            });
        } else if should_queue_entry_file(&child, file_type.as_ref(), config) {
            output.push(child);
        }
    }
    discovered
}

fn unreadable_path_error(path: &Path) -> String {
    format!("file or directory could not be read: {}", path.display())
}

fn should_consider_child(
    path: &Path,
    is_dir_for_rules: bool,
    config: &RunConfig,
    rules: &IgnoreRules,
) -> bool {
    if is_excluded_dir(path, config) {
        return false;
    }
    if rules.rules.is_empty() {
        return true;
    }
    !is_ignored_path(path, is_dir_for_rules, rules)
}

fn should_queue_entry_file(
    path: &Path,
    file_type: Option<&fs::FileType>,
    config: &RunConfig,
) -> bool {
    let Some(file_type) = file_type else {
        return false;
    };
    if file_type.is_dir() {
        return false;
    }
    if file_type.is_symlink() {
        if !config.include_symlinks {
            return false;
        }
        if fs::metadata(path)
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false)
        {
            return false;
        }
    } else if !file_type.is_file() {
        return false;
    }

    if !config.not_match.is_empty() {
        let path_text = path.to_string_lossy();
        if config
            .not_match
            .iter()
            .any(|regex| regex.is_match(&path_text))
        {
            return false;
        }
    }
    if path
        .file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|name| config.exclude_file.contains(name))
    {
        return false;
    }
    if !config.exclude_ext.is_empty() && language::path_has_any_extension(path, &config.exclude_ext)
    {
        return false;
    }
    if !config.include_ext.is_empty()
        && !language::path_has_any_extension(path, &config.include_ext)
    {
        return false;
    }

    if config.no_large {
        let Ok(metadata) = fs::symlink_metadata(path) else {
            return false;
        };
        if metadata.len() as i64 > config.large_byte_count {
            return false;
        }
    }

    if !config.count_ignore && is_suppressed_ignore_file(path) {
        return false;
    }

    !config.count_as.is_empty()
        || !config.include_ext.is_empty()
        || language::could_detect_from_path(path)
}

fn should_queue_file(
    path: &Path,
    metadata: &fs::Metadata,
    config: &RunConfig,
    rules: &IgnoreRules,
) -> bool {
    if !(metadata.is_file() || (metadata.file_type().is_symlink() && config.include_symlinks)) {
        return false;
    }
    if !rules.rules.is_empty() && is_ignored_path(path, false, rules) {
        return false;
    }
    if !config.not_match.is_empty() {
        let path_text = path.to_string_lossy();
        if config
            .not_match
            .iter()
            .any(|regex| regex.is_match(&path_text))
        {
            return false;
        }
    }
    if path
        .file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|name| config.exclude_file.contains(name))
    {
        return false;
    }
    if !config.exclude_ext.is_empty() && language::path_has_any_extension(path, &config.exclude_ext)
    {
        return false;
    }
    if !config.include_ext.is_empty()
        && !language::path_has_any_extension(path, &config.include_ext)
    {
        return false;
    }

    if config.no_large && metadata.len() as i64 > config.large_byte_count {
        return false;
    }

    if !config.count_ignore && is_suppressed_ignore_file(path) {
        return false;
    }

    !config.count_as.is_empty()
        || !config.include_ext.is_empty()
        || language::could_detect_from_path(path)
}

fn is_suppressed_ignore_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|x| x.to_str())
        .map(|name| {
            let name = name.to_ascii_lowercase();
            name == ".gitignore" || name == ".ignore"
        })
        .unwrap_or(false)
}

fn is_ignored_path(path: &Path, is_dir: bool, rules: &IgnoreRules) -> bool {
    let mut matched = None::<usize>;
    if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
        if let Some(indices) = rules.exact_file.get(name) {
            matched = indices.last().copied();
        }
        for &index in &rules.wildcard_file {
            let rule = &rules.rules[index];
            if pattern_matches(rule, name) {
                matched = Some(matched.map_or(index, |current| current.max(index)));
            }
        }
    }

    let mut relative_cache = Vec::<(PathBuf, String)>::new();
    for &index in &rules.unanchored_file_negations {
        let rule = &rules.rules[index];
        let Some(relative) = cached_relative_to_slash(path, &rule.base, &mut relative_cache) else {
            continue;
        };
        if relative
            .split('/')
            .any(|component| pattern_matches(rule, component))
        {
            matched = Some(matched.map_or(index, |current| current.max(index)));
        }
    }
    for &index in &rules.path_or_dir {
        let rule = &rules.rules[index];
        let Some(relative) = cached_relative_to_slash(path, &rule.base, &mut relative_cache) else {
            continue;
        };
        if ignore_rule_matches_relative(rule, relative, is_dir) {
            matched = Some(matched.map_or(index, |current| current.max(index)));
        }
    }

    matched
        .map(|index| !rules.rules[index].negated)
        .unwrap_or(false)
}

fn cached_relative_to_slash<'a>(
    path: &Path,
    base: &Path,
    cache: &'a mut Vec<(PathBuf, String)>,
) -> Option<&'a str> {
    if let Some(index) = cache
        .iter()
        .position(|(cached_base, _)| cached_base == base)
    {
        return Some(cache[index].1.as_str());
    }
    let Ok(relative) = path.strip_prefix(base) else {
        return None;
    };
    let relative = path_to_slash(relative);
    if relative.is_empty() {
        return None;
    }
    cache.push((base.to_path_buf(), relative));
    cache.last().map(|(_, relative)| relative.as_str())
}

fn ignore_rule_matches_relative(rule: &IgnoreRule, relative: &str, is_dir: bool) -> bool {
    if !rule.directory_only && !rule.anchored && !rule.has_slash {
        return false;
    }

    if rule.directory_only {
        return directory_rule_matches(rule, relative, is_dir);
    }

    if rule.anchored || rule.has_slash {
        if pattern_matches(rule, relative) {
            return true;
        }
        if rule.negated {
            let mut end = relative.len();
            while let Some(next_end) = relative[..end].rfind('/') {
                end = next_end;
                if pattern_matches(rule, &relative[..end]) {
                    return true;
                }
            }
        }
        return false;
    }
    false
}

fn directory_rule_matches(rule: &IgnoreRule, relative: &str, is_dir: bool) -> bool {
    if rule.anchored || rule.has_slash {
        if !rule.has_wildcard {
            return relative == rule.pattern
                || relative
                    .strip_prefix(&rule.pattern)
                    .is_some_and(|suffix| suffix.starts_with('/'));
        }
        let mut end = relative.len();
        if is_dir && pattern_matches(rule, &relative[..end]) {
            return true;
        }
        loop {
            let Some(next_end) = relative[..end].rfind('/') else {
                return false;
            };
            end = next_end;
            if pattern_matches(rule, &relative[..end]) {
                return true;
            }
        }
    }

    let mut components = relative.split('/').peekable();
    while let Some(component) = components.next() {
        let is_last = components.peek().is_none();
        if pattern_matches(rule, component) && (is_dir || !is_last) {
            return true;
        }
    }
    false
}

fn path_to_slash(path: &Path) -> String {
    let mut out = String::new();
    for component in path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .filter(|component| !component.is_empty())
    {
        if !out.is_empty() {
            out.push('/');
        }
        out.push_str(component);
    }
    out
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    if !pattern.as_bytes().contains(&b'?') && !pattern.as_bytes().contains(&b'[') {
        let mut stars = pattern.match_indices('*');
        if let Some((star, _)) = stars.next() {
            if stars.next().is_none() {
                let (prefix, suffix) = pattern.split_at(star);
                let suffix = &suffix[1..];
                let middle_start = prefix.len();
                let middle_end = text.len().saturating_sub(suffix.len());
                return text.len() >= prefix.len() + suffix.len()
                    && text.starts_with(prefix)
                    && text.ends_with(suffix)
                    && !text.as_bytes()[middle_start..middle_end].contains(&b'/');
            }
        }
    }

    let pattern = pattern.as_bytes();
    let text = text.as_bytes();
    let mut memo = vec![vec![None; text.len() + 1]; pattern.len() + 1];
    wildcard_match_from(pattern, text, 0, 0, &mut memo)
}

fn wildcard_match_from(
    pattern: &[u8],
    text: &[u8],
    p_index: usize,
    t_index: usize,
    memo: &mut [Vec<Option<bool>>],
) -> bool {
    if let Some(value) = memo[p_index][t_index] {
        return value;
    }
    let matched = if p_index == pattern.len() {
        t_index == text.len()
    } else {
        match pattern[p_index] {
            b'*' => {
                if pattern.get(p_index + 1) == Some(&b'*') {
                    let after_double_star = p_index + 2;
                    if pattern.get(after_double_star) == Some(&b'/') {
                        let zero_directories = wildcard_match_from(
                            pattern,
                            text,
                            after_double_star + 1,
                            t_index,
                            memo,
                        );
                        zero_directories
                            || text[t_index..].iter().enumerate().any(|(offset, byte)| {
                                *byte == b'/'
                                    && wildcard_match_from(
                                        pattern,
                                        text,
                                        p_index,
                                        t_index + offset + 1,
                                        memo,
                                    )
                            })
                    } else {
                        wildcard_match_from(pattern, text, after_double_star, t_index, memo)
                            || (t_index < text.len()
                                && wildcard_match_from(pattern, text, p_index, t_index + 1, memo))
                    }
                } else {
                    wildcard_match_from(pattern, text, p_index + 1, t_index, memo)
                        || (t_index < text.len()
                            && text[t_index] != b'/'
                            && wildcard_match_from(pattern, text, p_index, t_index + 1, memo))
                }
            }
            b'?' => {
                t_index < text.len()
                    && text[t_index] != b'/'
                    && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
            }
            b'[' => {
                if let Some((next_index, class_matched)) =
                    match_character_class(pattern, p_index, text.get(t_index).copied())
                {
                    class_matched
                        && text.get(t_index) != Some(&b'/')
                        && wildcard_match_from(pattern, text, next_index, t_index + 1, memo)
                } else {
                    t_index < text.len()
                        && text[t_index] == b'['
                        && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
                }
            }
            byte => {
                t_index < text.len()
                    && text[t_index] == byte
                    && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
            }
        }
    };
    memo[p_index][t_index] = Some(matched);
    matched
}

fn match_character_class(
    pattern: &[u8],
    start: usize,
    text_byte: Option<u8>,
) -> Option<(usize, bool)> {
    let mut end = start + 1;
    while end < pattern.len() && pattern[end] != b']' {
        end += 1;
    }
    if end == pattern.len() || end == start + 1 {
        return None;
    }
    let text_byte = text_byte?;
    let mut cursor = start + 1;
    let negated = matches!(pattern.get(cursor), Some(b'!' | b'^'));
    if negated {
        cursor += 1;
    }

    let mut matched = false;
    while cursor < end {
        if cursor + 2 < end && pattern[cursor + 1] == b'-' {
            let low = pattern[cursor];
            let high = pattern[cursor + 2];
            let (low, high) = if low <= high {
                (low, high)
            } else {
                (high, low)
            };
            matched |= (low..=high).contains(&text_byte);
            cursor += 3;
        } else {
            matched |= pattern[cursor] == text_byte;
            cursor += 1;
        }
    }
    Some((end + 1, if negated { !matched } else { matched }))
}

fn pattern_matches(rule: &IgnoreRule, text: &str) -> bool {
    if rule.has_wildcard {
        wildcard_match(&rule.pattern, text)
    } else {
        rule.pattern == text
    }
}

fn process_candidates(paths: Vec<PathBuf>, config: &RunConfig) -> Result<Vec<FileStats>, String> {
    let configured_workers = effective_file_process_workers(config, paths.len());
    if configured_workers == 0 {
        return Ok(Vec::new());
    }
    let workers = configured_workers.max(1).min(paths.len().max(1));
    if workers <= 1 || paths.len() <= 1 {
        let mut stats = Vec::with_capacity(paths.len());
        for path in paths {
            if let Some(stat) = process_file(&path, config)? {
                stats.push(stat);
            }
        }
        return Ok(stats);
    }

    let paths = Arc::new(paths);
    let next = Arc::new(AtomicUsize::new(0));
    let config = Arc::new(config.clone());
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let paths = Arc::clone(&paths);
        let next = Arc::clone(&next);
        let config = Arc::clone(&config);
        handles.push(thread::spawn(move || -> Result<Vec<FileStats>, String> {
            let mut local = Vec::new();
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(path) = paths.get(index) else {
                    break;
                };
                if let Some(stat) = process_file(path, &config)? {
                    local.push(stat);
                }
            }
            Ok(local)
        }));
    }

    let mut stats = Vec::new();
    for handle in handles {
        let mut local = handle
            .join()
            .map_err(|_| "file processing worker panicked".to_string())??;
        stats.append(&mut local);
    }
    Ok(stats)
}

fn process_file(path: &Path, config: &RunConfig) -> Result<Option<FileStats>, String> {
    let read_start = Instant::now();
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) if config.binary => Vec::new(),
        Err(_) => return Ok(None),
    };
    let byte_len = bytes.len();
    if !config.binary && bytes.contains(&0) {
        return Ok(None);
    }
    if config.trace {
        trace_log(format!(
            "nanoseconds read into memory: {}: {}",
            path.display(),
            read_start.elapsed().as_nanos()
        ));
    }

    let extensions = if !config.include_ext.is_empty() || !config.count_as.is_empty() {
        language::file_extensions_for_filter(path)
    } else {
        Vec::new()
    };
    let included_by_extension = !config.include_ext.is_empty()
        && extensions
            .iter()
            .any(|ext| config.include_ext.contains(ext));
    let counted_as = if config.count_as.is_empty() {
        None
    } else {
        extensions
            .iter()
            .find_map(|ext| config.count_as.get(ext).map(String::as_str))
    };

    if can_process_without_utf8_contents(config) {
        if let Some((lang, rules, disable_complexity)) =
            detect_without_contents(path, &extensions, counted_as, config)
        {
            let count_bytes = strip_utf8_bom(&bytes);
            if let Some(mut stat) = count::count_bytes_fast(
                stat_path(path, config),
                lang,
                rules,
                count_bytes,
                config.no_complexity || disable_complexity,
            ) {
                stat.bytes = byte_len;
                return Ok(Some(stat));
            }
        }
    }

    let contents = match String::from_utf8(bytes) {
        Ok(contents) => contents,
        Err(err) => String::from_utf8_lossy(&err.into_bytes()).into_owned(),
    };
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(&contents);
    if config.no_large && exceeds_large_line_limit(contents, config.large_line_count) {
        return Ok(None);
    }

    let generated = config.detect_generated && is_generated(contents, config);
    let minified = config.detect_minified && is_minified(contents, config);
    if (generated && config.ignore_generated) || (minified && config.ignore_minified) {
        return Ok(None);
    }

    let detected = counted_as
        .and_then(|value| {
            language::resolve_count_as(value).map(|lang| (lang.name.to_string(), Some(lang), false))
        })
        .or_else(|| {
            counted_as.map(|value| (value.to_string(), language::language_by_name(value), false))
        })
        .or_else(|| {
            (!config.include_ext.is_empty()).then(|| {
                extensions
                    .iter()
                    .filter(|ext| config.include_ext.contains(*ext))
                    .find_map(|ext| language::detect_from_normalized_extension(ext, contents))
                    .map(|lang| (lang.name.to_string(), Some(lang), false))
            })?
        })
        .or_else(|| {
            language::detect(path, contents).map(|lang| (lang.name.to_string(), Some(lang), false))
        })
        .map(|(language_name, rules, disable_complexity)| {
            if let Some((remapped_name, remapped_rules)) =
                remap_language_generic(contents, &config.remap_all)
            {
                (remapped_name, remapped_rules, true)
            } else {
                (language_name, rules, disable_complexity)
            }
        })
        .or_else(|| {
            (!included_by_extension).then(|| {
                remap_language(contents, &config.remap_unknown)
                    .map(|(language_name, rules)| (language_name, rules, false))
            })?
        });

    Ok(detected.map(|(lang, rules, disable_complexity)| {
        let process_start = Instant::now();
        let mut stat = count::count_text(
            stat_path(path, config),
            lang,
            rules,
            contents,
            config.no_complexity || disable_complexity,
            config.uloc,
            config.character,
        );
        if config.trace {
            trace_counted_lines(path, contents);
            trace_log(format!(
                "nanoseconds process: {}: {}",
                path.display(),
                process_start.elapsed().as_nanos()
            ));
        }
        stat.bytes = byte_len;
        stat.generated = generated;
        stat.minified = minified;
        stat
    }))
}

fn strip_utf8_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes)
}

fn can_process_without_utf8_contents(config: &RunConfig) -> bool {
    !config.trace
        && !config.uloc
        && !config.character
        && !config.no_large
        && !config.detect_generated
        && !config.detect_minified
        && config.remap_all.is_empty()
        && config.remap_unknown.is_empty()
}

fn detect_without_contents(
    path: &Path,
    extensions: &[String],
    counted_as: Option<&str>,
    config: &RunConfig,
) -> Option<(String, Option<&'static language::Language>, bool)> {
    if let Some(value) = counted_as {
        if let Some(lang) = language::resolve_count_as(value) {
            return Some((lang.name.to_string(), Some(lang), false));
        }
        return Some((value.to_string(), language::language_by_name(value), false));
    }

    if !config.include_ext.is_empty() {
        return extensions
            .iter()
            .filter(|ext| config.include_ext.contains(*ext))
            .find_map(|ext| language::detect_from_normalized_extension_if_unambiguous(ext))
            .map(|lang| (lang.name.to_string(), Some(lang), false));
    }

    language::detect_path_if_unambiguous(path)
        .map(|lang| (lang.name.to_string(), Some(lang), false))
}

fn needs_file_paths(config: &RunConfig) -> bool {
    config.by_file
        || matches!(config.format.as_str(), "csv-stream" | "sql" | "sql-insert")
        || config.format_multi.as_deref().is_some_and(|spec| {
            spec.split(',').any(|item| {
                let fmt = item
                    .split_once(':')
                    .map(|(fmt, _)| fmt)
                    .unwrap_or(item)
                    .to_ascii_lowercase();
                matches!(fmt.as_str(), "csv-stream" | "sql" | "sql-insert")
            })
        })
}

fn stat_path(path: &Path, config: &RunConfig) -> String {
    if needs_file_paths(config) {
        path.display().to_string()
    } else {
        String::new()
    }
}

fn trace_counted_lines(path: &Path, contents: &str) {
    for (index, line) in contents.lines().enumerate() {
        trace_log(format!(
            "{} line {} ended with state: 1: counted as {}",
            path.display(),
            index + 1,
            trace_line_kind(line)
        ));
    }
}

fn trace_line_kind(line: &str) -> &'static str {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        "blank"
    } else if trimmed.starts_with("//")
        || trimmed.starts_with('#')
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
    {
        "comment"
    } else {
        "code"
    }
}

fn remap_language(
    contents: &str,
    mappings: &[(String, String)],
) -> Option<(String, Option<&'static language::Language>)> {
    mappings.iter().find_map(|(needle, language_name)| {
        contents.contains(needle).then(|| {
            (
                language_name.clone(),
                language::language_by_name(language_name),
            )
        })
    })
}

fn remap_language_generic(
    contents: &str,
    mappings: &[(String, String)],
) -> Option<(String, Option<&'static language::Language>)> {
    mappings.iter().find_map(|(needle, language_name)| {
        contents
            .contains(needle)
            .then(|| (language_name.clone(), None))
    })
}

fn is_excluded_dir(path: &Path, config: &RunConfig) -> bool {
    path.file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|name| config.exclude_dir.contains(name))
}

fn write_output(rendered: &str, output: Option<&str>) -> Result<(), String> {
    if let Some(path) = output {
        let _ = fs::write(path, rendered);
        println!("results written to {path}");
        Ok(())
    } else {
        print!("{rendered}");
        Ok(())
    }
}

fn write_format_multi(
    spec: &str,
    stats: &[FileStats],
    config: &RunConfig,
    run_start: Instant,
) -> Result<(), String> {
    let mut stdout = String::new();
    for item in spec.split(',') {
        let Some((fmt_raw, target)) = split_format_multi_item(item) else {
            continue;
        };
        let fmt = fmt_raw.to_ascii_lowercase();
        if fmt == "csv-stream" {
            let rendered = format::render(
                stats,
                &fmt,
                &config.sort_by,
                render_options(config, run_start.elapsed().as_secs_f64()),
            )?;
            print!("{rendered}");
            continue;
        }

        let rendered = if format::FORMATS.contains(&fmt.as_str()) {
            format::render(
                stats,
                &fmt,
                &config.sort_by,
                render_options(config, run_start.elapsed().as_secs_f64()),
            )?
        } else {
            String::new()
        };

        if target == "stdout" {
            stdout.push_str(&rendered);
            stdout.push('\n');
        } else if let Err(err) = fs::write(target, rendered) {
            print!("{target} unable to be written to for format {fmt_raw}: {err}");
        }
    }
    print!("{stdout}");
    Ok(())
}

fn split_format_multi_item(item: &str) -> Option<(&str, &str)> {
    let mut parts = item.split(':');
    let fmt = parts.next()?;
    let target = parts.next()?;
    parts.next().is_none().then_some((fmt, target))
}

fn render_options(config: &RunConfig, elapsed_seconds: f64) -> format::RenderOptions {
    let sql_project = config
        .sql_project
        .clone()
        .filter(|project| !project.is_empty())
        .or_else(|| Some(config.paths.join(",")));
    format::RenderOptions {
        by_file: config.by_file,
        character: config.character,
        percent: config.percent,
        no_cocomo: config.no_cocomo,
        sloccount_format: config.sloccount_format,
        avg_wage: config.avg_wage,
        overhead: config.overhead,
        eaf: config.eaf,
        cocomo_project_type: config.cocomo_project_type.clone(),
        currency_symbol: config.currency_symbol.clone(),
        no_size: config.no_size,
        size_unit: config.size_unit.clone(),
        no_hborder: config.no_hborder,
        ci: config.ci,
        sql_project,
        elapsed_seconds,
        timestamp: sql_timestamp_utc(),
        locomo: config.locomo,
        locomo_preset: config.locomo_preset.clone(),
        locomo_review: config.locomo_review,
        locomo_config: config.locomo_config.clone(),
        locomo_input_price: config.locomo_input_price,
        locomo_output_price: config.locomo_output_price,
        locomo_tps: config.locomo_tps,
        locomo_cycles: config.locomo_cycles,
    }
}

fn remove_duplicate_files(stats: &mut Vec<FileStats>) {
    let mut seen = HashSet::new();
    stats.retain(|file| {
        seen.insert((
            file.language.clone(),
            file.lines,
            file.blanks,
            file.comments,
            file.code,
            file.bytes,
        ))
    });
}

fn is_generated(contents: &str, config: &RunConfig) -> bool {
    let head = contents
        .lines()
        .take(8)
        .collect::<Vec<_>>()
        .join("\n")
        .to_ascii_lowercase();
    config
        .generated_markers
        .iter()
        .any(|marker| head.contains(marker))
}

fn is_minified(contents: &str, config: &RunConfig) -> bool {
    let lines = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    lines > 0 && (contents.len() / lines) as i64 >= config.min_gen_line_length
}

fn exceeds_large_line_limit(contents: &str, limit: i64) -> bool {
    if limit < 0 {
        return true;
    }
    let limit = limit as usize;
    contents.lines().take(limit.saturating_add(1)).count() > limit
}
