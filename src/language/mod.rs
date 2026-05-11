pub fn detect(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
    {
        "go" => "Go",
        "rs" => "Rust",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "py" => "Python",
        "java" => "Java",
        "c" => "C",
        "h" => "C Header",
        "cpp" | "cc" | "cxx" => "C++",
        "md" => "Markdown",
        "json" => "JSON",
        "toml" => "TOML",
        _ => "Unknown",
    }
}
