use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use crate::language;

use super::config::{effective_directory_walker_workers, RunConfig};
use super::ignore::{
    is_ignored_path, is_suppressed_ignore_file, read_ignore_files_from_entries, IgnoreRules,
};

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

pub(super) fn collect_all_paths(config: &RunConfig) -> Result<Vec<PathBuf>, String> {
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

fn is_excluded_dir(path: &Path, config: &RunConfig) -> bool {
    path.file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|name| config.exclude_dir.contains(name))
}
