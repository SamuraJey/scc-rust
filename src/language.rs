use std::collections::HashMap;
use std::path::Path;

pub fn language_for(path: &Path, remap: &HashMap<String, String>) -> Option<String> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    if let Some(mapped) = remap.get(&ext) {
        return Some(mapped.clone());
    }
    let lang = match ext.as_str() {
        "go" => "Go",
        "rs" => "Rust",
        "py" | "pyw" => "Python",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "java" => "Java",
        "c" => "C",
        "h" => "C Header",
        "cc" | "cpp" | "cxx" | "hpp" => "C++",
        "cs" => "C#",
        "rb" => "Ruby",
        "php" => "PHP",
        "sh" | "bash" | "zsh" => "Shell",
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "md" | "markdown" => "Markdown",
        "toml" => "TOML",
        "sql" => "SQL",
        _ => return None,
    };
    Some(lang.to_string())
}

pub fn print_languages() {
    println!("Language,Extensions");
    for (name, exts) in [
        ("Go", "go"),
        ("Rust", "rs"),
        ("Python", "py,pyw"),
        ("JavaScript", "js,mjs,cjs"),
        ("TypeScript", "ts,tsx"),
        ("Java", "java"),
        ("C", "c"),
        ("C Header", "h"),
        ("C++", "cc,cpp,cxx,hpp"),
        ("Shell", "sh,bash,zsh"),
        ("HTML", "html,htm"),
        ("CSS", "css"),
        ("JSON", "json"),
        ("YAML", "yaml,yml"),
        ("Markdown", "md,markdown"),
    ] {
        println!("{name},{exts}");
    }
}
