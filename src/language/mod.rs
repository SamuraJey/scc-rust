use std::path::Path;

pub const LANGUAGES: &[(&str, &[&str])] = &[
    ("C", &["c"]),
    ("C Header", &["h"]),
    ("C++", &["cpp", "cc", "cxx"]),
    ("Go", &["go"]),
    ("JSON", &["json"]),
    ("Java", &["java"]),
    ("JavaScript", &["js"]),
    ("Markdown", &["md"]),
    ("Python", &["py"]),
    ("Rust", &["rs"]),
    ("TOML", &["toml"]),
    ("TypeScript", &["ts"]),
];

pub fn detect(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    detect_extension(&ext).unwrap_or("Unknown")
}

pub fn detect_extension(ext: &str) -> Option<&'static str> {
    LANGUAGES
        .iter()
        .find(|(_, extensions)| extensions.iter().any(|candidate| *candidate == ext))
        .map(|(name, _)| *name)
}

pub fn render_languages() -> String {
    let mut out = String::new();
    for (name, extensions) in LANGUAGES {
        out.push_str(&format!("{} ({})\n", name, extensions.join(",")));
    }
    out
}
