use std::collections::{HashMap, HashSet};
use std::thread;

use regex::Regex;

use super::diagnostics::{error_log, original_regex_error};

#[derive(Debug, Clone)]
pub(super) struct RunConfig {
    pub(super) paths: Vec<String>,
    pub(super) format: String,
    pub(super) sort_by: String,
    pub(super) character: bool,
    pub(super) percent: bool,
    pub(super) no_cocomo: bool,
    pub(super) sloccount_format: bool,
    pub(super) avg_wage: i64,
    pub(super) overhead: f64,
    pub(super) eaf: f64,
    pub(super) cocomo_project_type: String,
    pub(super) currency_symbol: String,
    pub(super) no_size: bool,
    pub(super) size_unit: String,
    pub(super) no_hborder: bool,
    pub(super) ci: bool,
    pub(super) debug: bool,
    pub(super) trace: bool,
    pub(super) verbose: bool,
    pub(super) by_file: bool,
    pub(super) no_complexity: bool,
    pub(super) output: Option<String>,
    pub(super) format_multi: Option<String>,
    pub(super) sql_project: Option<String>,
    pub(super) locomo: bool,
    pub(super) cost_comparison: bool,
    pub(super) locomo_preset: String,
    pub(super) locomo_review: f64,
    pub(super) locomo_config: String,
    pub(super) locomo_input_price: Option<f64>,
    pub(super) locomo_output_price: Option<f64>,
    pub(super) locomo_tps: Option<f64>,
    pub(super) locomo_cycles: Option<f64>,
    pub(super) languages: bool,
    pub(super) include_ext: HashSet<String>,
    pub(super) exclude_ext: HashSet<String>,
    pub(super) count_as: HashMap<String, String>,
    pub(super) remap_unknown: Vec<(String, String)>,
    pub(super) remap_all: Vec<(String, String)>,
    pub(super) exclude_file: HashSet<String>,
    pub(super) exclude_dir: HashSet<String>,
    pub(super) not_match: Vec<Regex>,
    pub(super) no_large: bool,
    pub(super) large_line_count: i64,
    pub(super) large_byte_count: i64,
    pub(super) include_symlinks: bool,
    pub(super) binary: bool,
    pub(super) count_ignore: bool,
    pub(super) use_ignore: bool,
    pub(super) use_gitignore: bool,
    pub(super) use_scc_ignore: bool,
    pub(super) use_gitmodule: bool,
    pub(super) no_duplicates: bool,
    pub(super) uloc: bool,
    pub(super) dryness: bool,
    pub(super) detect_generated: bool,
    pub(super) detect_minified: bool,
    pub(super) ignore_generated: bool,
    pub(super) ignore_minified: bool,
    pub(super) generated_markers: Vec<String>,
    pub(super) min_gen_line_length: i64,
    pub(super) file_process_job_workers: usize,
    pub(super) directory_walker_job_workers: usize,
    pub(super) file_process_job_workers_set: bool,
    pub(super) directory_walker_job_workers_set: bool,
    pub(super) file_list_queue_size: usize,
    pub(super) file_summary_job_queue_size: usize,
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

pub(super) fn default_worker_count() -> usize {
    thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .max(1)
}

pub(super) fn effective_directory_walker_workers(config: &RunConfig) -> usize {
    if !config.include_ext.is_empty() && !config.directory_walker_job_workers_set {
        config.directory_walker_job_workers.clamp(1, 12)
    } else {
        config.directory_walker_job_workers.max(1)
    }
}

pub(super) fn effective_file_process_workers(config: &RunConfig, path_count: usize) -> usize {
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

pub(super) fn parse_config(args: &[String]) -> Result<RunConfig, String> {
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
