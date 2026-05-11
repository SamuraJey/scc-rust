use crate::count::stats::count_file;
use crate::{config::Config, error::CliError, model::FileSummary};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn collect(config: &Config) -> Result<Vec<FileSummary>, CliError> {
    let mut out = Vec::new();
    for raw in &config.paths {
        let path = Path::new(raw);
        if !path.exists() {
            return Err(CliError::stdout(format!(
                "file or directory could not be read: {}\n",
                path.to_string_lossy()
            )));
        }
        visit(path, config, &mut out)?;
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn visit(path: &Path, config: &Config, out: &mut Vec<FileSummary>) -> Result<(), CliError> {
    let meta = fs::symlink_metadata(path).map_err(|_| {
        CliError::stdout(format!(
            "file or directory could not be read: {}\n",
            path.display()
        ))
    })?;
    if meta.is_dir() {
        if is_default_denied(path) {
            return Ok(());
        }
        let mut entries: Vec<PathBuf> = fs::read_dir(path)
            .map_err(|e| CliError::stderr(format!("{}\n", e)))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for entry in entries {
            visit(&entry, config, out)?;
        }
    } else if meta.is_file() {
        let Ok(contents) = fs::read_to_string(path) else {
            return Ok(());
        };
        if let Some(summary) = count_file(path, &contents, config.no_complexity) {
            out.push(summary);
        }
    }
    Ok(())
}

fn is_default_denied(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|s| s.to_str()),
        Some(".git" | ".hg" | ".svn")
    )
}
