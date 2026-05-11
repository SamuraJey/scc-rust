pub fn is_probably_minified(contents: &str, threshold: usize) -> bool {
    let lines: Vec<&str> = contents.lines().collect();
    !lines.is_empty() && contents.len() / lines.len() > threshold
}
