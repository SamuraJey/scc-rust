use crate::cli::Options;
use crate::language::language_for;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Stats {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Bytes")]
    pub bytes: u64,
    #[serde(rename = "Code")]
    pub code: u64,
    #[serde(rename = "Comment")]
    pub comment: u64,
    #[serde(rename = "Blank")]
    pub blank: u64,
    #[serde(rename = "Lines")]
    pub lines: u64,
    #[serde(rename = "Complexity")]
    pub complexity: u64,
    #[serde(rename = "Count")]
    pub files: u64,
    #[serde(skip_serializing_if = "Option::is_none", rename = "Files")]
    pub file_rows: Option<Vec<FileStats>>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct FileStats {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Language")]
    pub language: String,
    #[serde(rename = "Bytes")]
    pub bytes: u64,
    #[serde(rename = "Code")]
    pub code: u64,
    #[serde(rename = "Comment")]
    pub comment: u64,
    #[serde(rename = "Blank")]
    pub blank: u64,
    #[serde(rename = "Lines")]
    pub lines: u64,
    #[serde(rename = "Complexity")]
    pub complexity: u64,
}

pub fn collect(paths: &[String], opts: &Options) -> Result<Vec<Stats>, String> {
    let mut files = Vec::new();
    let paths = if paths.is_empty() {
        vec![".".to_string()]
    } else {
        paths.to_vec()
    };
    for p in paths {
        let path = PathBuf::from(&p);
        if !path.exists() {
            return Err(format!("unable to find path {}", p));
        }
        if path.is_file() {
            files.push(path);
        } else {
            for entry in WalkDir::new(&path)
                .follow_links(opts.include_symlinks)
                .into_iter()
                .filter_map(Result::ok)
            {
                let p = entry.path();
                if entry.file_type().is_dir() {
                    continue;
                }
                if should_skip(p, opts) {
                    continue;
                }
                files.push(p.to_path_buf());
            }
        }
    }
    files.sort();
    let mut seen = HashSet::new();
    let mut by_lang: BTreeMap<String, Stats> = BTreeMap::new();
    let remap = parse_count_as(&opts.count_as);
    for file in files {
        if should_skip(&file, opts) {
            continue;
        }
        let Some(lang) = language_for(&file, &remap) else {
            continue;
        };
        let metadata = match fs::metadata(&file) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if opts.no_large && (metadata.len() > opts.large_byte_count) {
            continue;
        }
        let content = match fs::read_to_string(&file) {
            Ok(c) => c,
            Err(_) => continue,
        };
        if opts.no_large && (content.lines().count() as u64 > opts.large_line_count) {
            continue;
        }
        if opts.no_duplicates && !seen.insert(content.clone()) {
            continue;
        }
        let fs = count_file(&file, &lang, &content);
        let row = by_lang.entry(lang.clone()).or_insert_with(|| Stats {
            name: lang,
            ..Default::default()
        });
        row.bytes += fs.bytes;
        row.code += fs.code;
        row.comment += fs.comment;
        row.blank += fs.blank;
        row.lines += fs.lines;
        row.complexity += fs.complexity;
        row.files += 1;
        if opts.by_file {
            row.file_rows.get_or_insert_with(Vec::new).push(fs);
        }
    }
    let mut rows: Vec<_> = by_lang.into_values().collect();
    for r in &mut rows {
        if let Some(files) = &mut r.file_rows {
            files.sort_by(|a, b| a.name.cmp(&b.name));
        }
    }
    rows.sort_by(|a, b| b.files.cmp(&a.files).then_with(|| a.name.cmp(&b.name)));
    Ok(rows)
}

fn parse_count_as(value: &str) -> HashMap<String, String> {
    value
        .split(',')
        .filter_map(|pair| {
            let (k, v) = pair.split_once(':')?;
            Some((
                k.trim().trim_start_matches('.').to_ascii_lowercase(),
                v.trim().trim_matches('"').to_string(),
            ))
        })
        .collect()
}

fn should_skip(p: &Path, opts: &Options) -> bool {
    let s = p.to_string_lossy();
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if !opts.count_ignore && matches!(name, ".gitignore" | ".ignore" | ".sccignore") {
        return true;
    }
    if p.components()
        .any(|c| matches!(c.as_os_str().to_str(), Some(".git" | ".hg" | ".svn")))
    {
        return true;
    }
    if opts.exclude_file.iter().any(|x| x == name) {
        return true;
    }
    if opts
        .exclude_dir
        .iter()
        .any(|x| s.split('/').any(|part| part == x))
    {
        return true;
    }
    let ext = p
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !opts.include_ext.is_empty()
        && !opts
            .include_ext
            .iter()
            .any(|x| x.trim_start_matches('.').eq_ignore_ascii_case(&ext))
    {
        return true;
    }
    if opts
        .exclude_ext
        .iter()
        .any(|x| x.trim_start_matches('.').eq_ignore_ascii_case(&ext))
    {
        return true;
    }
    for re in &opts.not_match {
        if re.is_match(&s) {
            return true;
        }
    }
    false
}

fn count_file(path: &Path, language: &str, content: &str) -> FileStats {
    let mut out = FileStats {
        name: path.to_string_lossy().to_string(),
        language: language.to_string(),
        bytes: content.len() as u64,
        ..Default::default()
    };
    let mut in_block = false;
    for line in content.lines() {
        out.lines += 1;
        let t = line.trim();
        if t.is_empty() {
            out.blank += 1;
            continue;
        }
        if in_block {
            out.comment += 1;
            if t.contains("*/") {
                in_block = false;
            }
            continue;
        }
        if t.starts_with("//") || t.starts_with('#') || t.starts_with("--") || t.starts_with("<!--")
        {
            out.comment += 1;
            continue;
        }
        if t.starts_with("/*") {
            out.comment += 1;
            if !t.contains("*/") {
                in_block = true;
            }
            continue;
        }
        out.code += 1;
        out.complexity += t.matches(" if ").count() as u64
            + t.matches(" for ").count() as u64
            + t.matches(" while ").count() as u64
            + t.matches("&&").count() as u64
            + t.matches("||").count() as u64;
    }
    out
}
