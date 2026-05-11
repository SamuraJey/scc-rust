use super::{comments::is_line_comment, complexity::simple_complexity};
use crate::language::{detect_language, load::LANGUAGES};
use crate::model::FileSummary;
use std::path::Path;

pub fn count_file(path: &Path, contents: &str, no_complexity: bool) -> Option<FileSummary> {
    let language = detect_language(path, contents)?;
    let markers = LANGUAGES
        .iter()
        .find(|l| l.name == language)
        .map(|l| l.line_comments)
        .unwrap_or(&[]);
    let mut summary = FileSummary {
        path: path.to_string_lossy().to_string(),
        language: language.to_string(),
        ..Default::default()
    };
    for line in contents.lines() {
        summary.lines += 1;
        if line.trim().is_empty() {
            summary.blanks += 1;
        } else if is_line_comment(line, markers) {
            summary.comments += 1;
        } else {
            summary.code += 1;
            if !no_complexity {
                summary.complexity += simple_complexity(line);
            }
        }
    }
    Some(summary)
}
