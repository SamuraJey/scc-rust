use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::count;
use crate::format;
use crate::language;
use crate::model::FileStats;

#[derive(Debug, Clone)]
struct RunConfig {
    paths: Vec<String>,
    format: String,
    by_file: bool,
    no_complexity: bool,
    output: Option<String>,
    format_multi: Option<String>,
    languages: bool,
    include_ext: HashSet<String>,
    exclude_ext: HashSet<String>,
    count_as: HashMap<String, String>,
    exclude_file: HashSet<String>,
    exclude_dir: HashSet<String>,
    not_match: Vec<String>,
    no_large: bool,
    large_line_count: usize,
    large_byte_count: usize,
    include_symlinks: bool,
    binary: bool,
    no_duplicates: bool,
    uloc: bool,
    dryness: bool,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            paths: vec![".".to_string()],
            format: "tabular".to_string(),
            by_file: false,
            no_complexity: false,
            output: None,
            format_multi: None,
            languages: false,
            include_ext: HashSet::new(),
            exclude_ext: HashSet::new(),
            count_as: HashMap::new(),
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
            exclude_dir: [".git", ".hg", ".svn", "target"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            not_match: Vec::new(),
            no_large: false,
            large_line_count: 40_000,
            large_byte_count: 1_000_000,
            include_symlinks: false,
            binary: false,
            no_duplicates: false,
            uloc: false,
            dryness: false,
        }
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let config = parse_config(args)?;
    if config.languages {
        print!("{}", language::render_languages());
        return Ok(());
    }
    let mut stats = Vec::new();
    for path in &config.paths {
        collect(Path::new(path), &config, &mut stats)?;
    }
    if config.no_duplicates {
        remove_duplicate_files(&mut stats);
    }
    stats.sort_by(|a, b| a.language.cmp(&b.language).then(a.path.cmp(&b.path)));
    if let Some(spec) = &config.format_multi {
        write_format_multi(spec, &stats, &config)?;
        return Ok(());
    }
    let rendered = format::render(&stats, &config.format, config.by_file)?;
    write_output(&rendered, config.output.as_deref())
}

fn parse_config(args: &[String]) -> Result<RunConfig, String> {
    let mut cfg = RunConfig::default();
    cfg.paths.clear();
    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-f" | "--format" => {
                cfg.format = need_value(args, i, arg)?;
                i += 2;
                continue;
            }
            "-o" | "--output" => {
                cfg.output = Some(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--format-multi" => {
                cfg.format_multi = Some(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--by-file" => cfg.by_file = true,
            "--include-symlinks" => cfg.include_symlinks = true,
            "--binary" => cfg.binary = true,
            "-d" | "--no-duplicates" => cfg.no_duplicates = true,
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
                cfg.not_match.push(need_value(args, i, arg)?);
                i += 2;
                continue;
            }
            "--no-large" => cfg.no_large = true,
            "--large-line-count" => {
                cfg.large_line_count = need_value(args, i, arg)?
                    .parse()
                    .map_err(|_| format!("invalid value for {arg}"))?;
                i += 2;
                continue;
            }
            "--large-byte-count" => {
                cfg.large_byte_count = need_value(args, i, arg)?
                    .parse()
                    .map_err(|_| format!("invalid value for {arg}"))?;
                i += 2;
                continue;
            }
            "-s"
            | "--sort"
            | "--file-gc-count"
            | "--file-list-queue-size"
            | "--file-process-job-workers"
            | "--file-summary-job-queue-size"
            | "--directory-walker-job-workers"
            | "--avg-wage"
            | "--overhead"
            | "--eaf"
            | "--cocomo-project-type"
            | "--size-unit"
            | "--generated-markers"
            | "--min-gen-line-length"
            | "--sql-project"
            | "--remap-unknown"
            | "--remap-all"
            | "--currency-symbol"
            | "--locomo-preset"
            | "--locomo-review"
            | "--locomo-config"
            | "--locomo-input-price"
            | "--locomo-output-price"
            | "--locomo-tps"
            | "--locomo-cycles" => {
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
    if !format::FORMATS.contains(&cfg.format.as_str()) {
        return Err(format!("invalid format: {}", cfg.format));
    }
    Ok(cfg)
}

fn need_value(args: &[String], index: usize, flag: &str) -> Result<String, String> {
    args.get(index + 1)
        .filter(|v| !v.starts_with('-'))
        .cloned()
        .ok_or_else(|| format!("flag needs an argument: {flag}"))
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
        let (ext, lang) = item
            .split_once(':')
            .ok_or_else(|| format!("invalid count-as mapping: {item}"))?;
        map.insert(
            ext.trim().trim_start_matches('.').to_ascii_lowercase(),
            lang.trim().trim_matches('"').to_string(),
        );
    }
    Ok(())
}

fn collect(path: &Path, config: &RunConfig, out: &mut Vec<FileStats>) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|_| format!("No such file or directory '{}'.", path.display()))?;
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
        let mut entries: Vec<PathBuf> = fs::read_dir(path)
            .map_err(|err| format!("{}: {}", path.display(), err))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|p| !is_excluded_dir(p, config))
            .collect();
        entries.sort();
        for entry in entries {
            collect(&entry, config, out)?;
        }
        return Ok(());
    }
    if metadata.is_file() || (metadata.file_type().is_symlink() && config.include_symlinks) {
        let path_text = path.to_string_lossy();
        if config
            .not_match
            .iter()
            .any(|needle| path_text.contains(needle))
        {
            return Ok(());
        }
        if path
            .file_name()
            .and_then(|x| x.to_str())
            .is_some_and(|name| config.exclude_file.contains(name))
        {
            return Ok(());
        }
        let ext = path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if config.exclude_ext.contains(&ext) {
            return Ok(());
        }
        if !config.include_ext.is_empty() && !config.include_ext.contains(&ext) {
            return Ok(());
        }
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(_) if config.binary => String::new(),
            Err(_) => return Ok(()),
        };
        if config.no_large
            && (contents.len() > config.large_byte_count
                || contents.lines().count() > config.large_line_count)
        {
            return Ok(());
        }
        let lang = config
            .count_as
            .get(&ext)
            .cloned()
            .unwrap_or_else(|| language::detect(path).to_string());
        if lang != "Unknown" {
            out.push(count::count_text(
                path.display().to_string(),
                lang,
                &contents,
                config.no_complexity,
            ));
        }
    }
    Ok(())
}

fn is_excluded_dir(path: &Path, config: &RunConfig) -> bool {
    path.file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|name| config.exclude_dir.contains(name))
}

fn write_output(rendered: &str, output: Option<&str>) -> Result<(), String> {
    if let Some(path) = output {
        fs::write(path, rendered).map_err(|err| err.to_string())
    } else {
        print!("{rendered}");
        Ok(())
    }
}

fn write_format_multi(spec: &str, stats: &[FileStats], config: &RunConfig) -> Result<(), String> {
    for item in spec.split(',').filter(|part| !part.is_empty()) {
        let (fmt, target) = item
            .split_once(':')
            .ok_or_else(|| format!("invalid format-multi item: {item}"))?;
        if !format::FORMATS.contains(&fmt) {
            return Err(format!("invalid format: {fmt}"));
        }
        let rendered = format::render(stats, fmt, config.by_file)?;
        if target == "stdout" {
            print!("{rendered}");
        } else {
            fs::write(target, rendered).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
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
