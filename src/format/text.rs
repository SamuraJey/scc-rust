use crate::model::FileStats;

pub(super) fn truncate_for_original(value: &str, limit: usize) -> String {
    if value.len() <= limit {
        return value.to_string();
    }
    let prefix_len = limit.saturating_sub(1);
    let mut end = prefix_len.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &value[..end])
}

pub(super) fn trim_file_path_for_original(value: &str, limit: usize) -> String {
    let chars = value.chars().collect::<Vec<_>>();
    if chars.len() <= limit {
        return value.to_string();
    }
    let keep = limit.saturating_sub(1);
    let start = chars.len().saturating_sub(keep);
    let suffix = chars[start..].iter().collect::<String>().trim().to_string();
    format!("~{suffix}")
}

pub(super) fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
pub(super) fn csv(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub(super) fn csv_always(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub(super) fn sql_escape(value: &str) -> String {
    value.replace('\0', "").replace('\'', "''")
}

pub(super) fn json_float(value: f64) -> String {
    if value.is_finite() {
        format!("{value}")
    } else {
        "0".to_string()
    }
}

pub(super) fn sql_project(files: &[FileStats]) -> String {
    files
        .first()
        .map(|file| {
            std::path::Path::new(&file.path)
                .parent()
                .and_then(|parent| parent.to_str())
                .unwrap_or(".")
                .to_string()
        })
        .unwrap_or_else(|| ".".to_string())
}
