use std::fs;
use std::path::{Path, PathBuf};

use crate::count;
use crate::format;
use crate::language;
use crate::model::FileStats;

pub fn run(args: &[String]) -> Result<(), String> {
    let paths = parse_paths(args)?;
    let mut stats = Vec::new();
    for path in paths {
        collect(Path::new(&path), &mut stats)?;
    }
    stats.sort_by(|a, b| a.language.cmp(&b.language).then(a.path.cmp(&b.path)));
    format::print_tabular(&stats);
    Ok(())
}

fn parse_paths(args: &[String]) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-f"
            | "--format"
            | "-o"
            | "--output"
            | "-s"
            | "--sort"
            | "-i"
            | "--include-ext"
            | "-x"
            | "--exclude-ext"
            | "-n"
            | "--exclude-file"
            | "--exclude-dir"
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
            | "-M"
            | "--not-match"
            | "--large-line-count"
            | "--large-byte-count"
            | "--count-as"
            | "--format-multi"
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
                i += 2;
                continue;
            }
            _ if arg.starts_with('-') => {
                i += 1;
                continue;
            }
            _ => paths.push(arg.clone()),
        }
        i += 1;
    }
    if paths.is_empty() {
        paths.push(".".to_string());
    }
    Ok(paths)
}

fn collect(path: &Path, out: &mut Vec<FileStats>) -> Result<(), String> {
    let metadata = fs::metadata(path)
        .map_err(|_| format!("No such file or directory '{}'.", path.display()))?;
    if metadata.is_dir() {
        let mut entries: Vec<PathBuf> = fs::read_dir(path)
            .map_err(|err| format!("{}: {}", path.display(), err))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|p| !is_default_excluded(p))
            .collect();
        entries.sort();
        for entry in entries {
            collect(&entry, out)?;
        }
        return Ok(());
    }
    if metadata.is_file() {
        let contents = fs::read_to_string(path).unwrap_or_default();
        let lang = language::detect(path).to_string();
        if lang != "Unknown" {
            out.push(count::count_text(
                path.display().to_string(),
                lang,
                &contents,
            ));
        }
    }
    Ok(())
}

fn is_default_excluded(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|x| x.to_str()),
        Some(".git" | ".hg" | ".svn" | "target")
    )
}
