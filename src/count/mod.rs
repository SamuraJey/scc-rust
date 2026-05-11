use crate::model::FileStats;

pub fn count_text(
    path: String,
    language: String,
    contents: &str,
    no_complexity: bool,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: contents.len(),
        ..FileStats::default()
    };
    let mut in_block = false;
    for line in contents.lines() {
        stats.lines += 1;
        let trimmed = line.trim();
        if trimmed.is_empty() && !in_block {
            stats.blanks += 1;
        } else if in_block {
            stats.comments += 1;
            if trimmed.contains("*/") {
                in_block = false;
            }
        } else if trimmed.starts_with("//")
            || trimmed.starts_with('#')
            || trimmed.starts_with('*')
            || trimmed.starts_with("--")
        {
            stats.comments += 1;
        } else if trimmed.starts_with("/*") {
            stats.comments += 1;
            if !trimmed.contains("*/") {
                in_block = true;
            }
        } else {
            stats.code += 1;
            if !no_complexity {
                stats.complexity += simple_complexity(line);
            }
        }
    }
    stats
}

fn simple_complexity(line: &str) -> usize {
    [
        " if ", "if(", " for ", "for(", " while ", "while(", " match ", " case ", "&&", "||",
    ]
    .iter()
    .filter(|needle| line.contains(**needle))
    .count()
}
