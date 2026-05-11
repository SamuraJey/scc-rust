use super::load::LANGUAGES;
use std::path::Path;

pub fn detect_language(path: &Path, contents: &str) -> Option<&'static str> {
    if let Some(name) = detect_by_shebang(contents) {
        return Some(name);
    }
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    LANGUAGES
        .iter()
        .find(|l| l.extensions.iter().any(|e| *e == ext))
        .map(|l| l.name)
}

fn detect_by_shebang(contents: &str) -> Option<&'static str> {
    let first = contents.lines().next()?;
    if !first.starts_with("#!") {
        return None;
    }
    if first.contains("python") {
        Some("Python")
    } else if first.contains("node") {
        Some("JavaScript")
    } else {
        None
    }
}
