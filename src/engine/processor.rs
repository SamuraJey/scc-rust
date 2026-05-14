use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use crate::count;
use crate::language;
use crate::model::FileStats;

use super::config::{effective_file_process_workers, RunConfig};
use super::diagnostics::trace_log;

pub(super) fn process_candidates(
    paths: Vec<PathBuf>,
    config: &RunConfig,
) -> Result<Vec<FileStats>, String> {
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

pub(super) fn needs_file_paths(config: &RunConfig) -> bool {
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

pub(super) fn remove_duplicate_files(stats: &mut Vec<FileStats>) {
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
