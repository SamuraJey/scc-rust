use crate::model::FileStats;

pub fn count_text(path: String, language: String, contents: &str) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        ..FileStats::default()
    };
    for line in contents.lines() {
        stats.lines += 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            stats.blanks += 1;
        } else if trimmed.starts_with("//")
            || trimmed.starts_with('#')
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*')
        {
            stats.comments += 1;
        } else {
            stats.code += 1;
        }
    }
    stats
}
