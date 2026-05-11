pub fn is_line_comment(line: &str, markers: &[&str]) -> bool {
    let trimmed = line.trim_start();
    markers.iter().any(|m| trimmed.starts_with(m))
}
