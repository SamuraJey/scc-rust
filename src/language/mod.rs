use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

mod generated;
pub use generated::LANGUAGES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub start: &'static str,
    pub end: &'static str,
    pub ignore_escape: bool,
    pub doc_string: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
    pub filenames: &'static [&'static str],
    pub shebangs: &'static [&'static str],
    pub keywords: &'static [&'static str],
    pub line_comments: &'static [&'static str],
    pub multi_line: &'static [(&'static str, &'static str)],
    pub quotes: &'static [Quote],
    pub complexity_checks: &'static [&'static str],
    pub complexity_checks_postfix: &'static [&'static str],
    pub complexity_checks_postfix_excludes: &'static [&'static str],
    pub nested_multiline: bool,
}

#[derive(Debug, Default)]
struct LanguageIndex {
    extension_to_languages: HashMap<String, Vec<usize>>,
    filename_to_language: HashMap<String, usize>,
    shebang_to_language: HashMap<String, usize>,
    name_to_language: HashMap<String, usize>,
}

static INDEX: OnceLock<LanguageIndex> = OnceLock::new();

fn index() -> &'static LanguageIndex {
    INDEX.get_or_init(|| {
        let mut index = LanguageIndex::default();
        for (idx, language) in LANGUAGES.iter().enumerate() {
            index
                .name_to_language
                .insert(language.name.to_ascii_lowercase(), idx);
            for ext in language.extensions {
                index
                    .extension_to_languages
                    .entry(ext.to_ascii_lowercase())
                    .or_default()
                    .push(idx);
            }
            for filename in language.filenames {
                index
                    .filename_to_language
                    .insert(filename.to_ascii_lowercase(), idx);
            }
            for shebang in language.shebangs {
                index
                    .shebang_to_language
                    .insert(shebang.to_ascii_lowercase(), idx);
            }
        }
        index
    })
}

pub fn detect(path: &Path, contents: &str) -> Option<&'static Language> {
    let filename = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let idx = index();

    if let Some(&language_idx) = idx.filename_to_language.get(filename.as_str()) {
        return Some(&LANGUAGES[language_idx]);
    }

    if likely_shebang_candidate(&filename) {
        if let Some(language) = detect_shebang(contents) {
            return Some(language);
        }
    }

    let candidates = possible_language_indexes(&filename);
    choose_language(&filename, contents, candidates)
}

pub fn could_detect_from_path(path: &Path) -> bool {
    let Some(filename) = path.file_name().and_then(|x| x.to_str()) else {
        return false;
    };
    let filename = filename.to_ascii_lowercase();
    let idx = index();
    idx.filename_to_language.contains_key(filename.as_str())
        || has_possible_language_indexes(&filename)
        || likely_shebang_candidate(&filename)
}

pub fn detect_from_normalized_extension(ext: &str, contents: &str) -> Option<&'static Language> {
    choose_language("", contents, possible_language_indexes_for_extension(ext))
}

pub fn detect_from_normalized_extension_if_unambiguous(ext: &str) -> Option<&'static Language> {
    match possible_language_indexes_for_extension(ext)? {
        [single] => Some(&LANGUAGES[*single]),
        _ => None,
    }
}

pub fn detect_path_if_unambiguous(path: &Path) -> Option<&'static Language> {
    let filename = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let idx = index();
    if let Some(&language_idx) = idx.filename_to_language.get(filename.as_str()) {
        return Some(&LANGUAGES[language_idx]);
    }
    match possible_language_indexes(&filename)? {
        [single] => Some(&LANGUAGES[*single]),
        _ => None,
    }
}

pub fn language_by_name(name: &str) -> Option<&'static Language> {
    index()
        .name_to_language
        .get(&name.to_ascii_lowercase())
        .map(|&idx| &LANGUAGES[idx])
}

pub fn language_by_extension(ext: &str) -> Option<&'static Language> {
    let ext = ext.trim_start_matches('.').to_ascii_lowercase();
    possible_language_indexes_for_extension(&ext)
        .and_then(|languages| languages.first())
        .map(|&idx| &LANGUAGES[idx])
}

pub fn resolve_count_as(value: &str) -> Option<&'static Language> {
    language_by_name(value).or_else(|| language_by_extension(value))
}

pub fn file_extensions_for_filter(path: &Path) -> Vec<String> {
    let Some(name) = path.file_name().and_then(|x| x.to_str()) else {
        return Vec::new();
    };
    let mut extensions = Vec::with_capacity(2);
    let first = file_extension(name);
    if !first.is_empty() {
        extensions.push(first.clone());
        let second = file_extension(&first);
        if !second.is_empty() && second != first {
            extensions.push(second);
        }
    }
    extensions
}

pub fn path_has_any_extension(path: &Path, extensions: &HashSet<String>) -> bool {
    let Some(name) = path.file_name().and_then(|x| x.to_str()) else {
        return false;
    };
    let first = file_extension(name);
    if first.is_empty() {
        return false;
    }
    if extensions.contains(&first) {
        return true;
    }
    let second = file_extension(&first);
    !second.is_empty() && second != first && extensions.contains(&second)
}

pub fn render_languages() -> String {
    let mut languages: Vec<&Language> = LANGUAGES.iter().collect();
    languages.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });

    let mut out = String::new();
    for language in languages {
        let values = language
            .extensions
            .iter()
            .chain(language.filenames.iter())
            .copied()
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&format!("{} ({})\n", language.name, values));
    }
    out
}

fn possible_language_indexes(filename: &str) -> Option<&'static [usize]> {
    let idx = index();
    if filename.contains('.') {
        if let Some(languages) = idx.extension_to_languages.get(filename) {
            return Some(languages);
        }
    }

    let extension = file_extension(filename);
    if extension.is_empty() {
        return None;
    }

    if let Some(languages) = idx.extension_to_languages.get(extension.as_str()) {
        return Some(languages);
    }

    let fallback = file_extension(&extension);
    if fallback != extension {
        if let Some(languages) = idx.extension_to_languages.get(fallback.as_str()) {
            return Some(languages);
        }
    }

    None
}

fn has_possible_language_indexes(filename: &str) -> bool {
    let idx = index();
    if filename.contains('.') && idx.extension_to_languages.contains_key(filename) {
        return true;
    }

    let extension = file_extension(filename);
    if extension.is_empty() {
        return false;
    }
    if idx.extension_to_languages.contains_key(extension.as_str()) {
        return true;
    }

    let fallback = file_extension(&extension);
    fallback != extension && idx.extension_to_languages.contains_key(fallback.as_str())
}

fn possible_language_indexes_for_extension(ext: &str) -> Option<&'static [usize]> {
    let idx = index();
    if let Some(languages) = idx.extension_to_languages.get(ext) {
        return Some(languages);
    }
    let fallback = file_extension(ext);
    if fallback != ext {
        if let Some(languages) = idx.extension_to_languages.get(fallback.as_str()) {
            return Some(languages);
        }
    }
    None
}

fn choose_language(
    filename: &str,
    contents: &str,
    candidates: Option<&[usize]>,
) -> Option<&'static Language> {
    let candidates = candidates?;
    match candidates {
        [] => None,
        [single] => Some(&LANGUAGES[*single]),
        many => {
            let search = if contents.len() > 20_000 {
                &contents[..safe_prefix_boundary(contents, 20_000)]
            } else {
                contents
            };
            let mut primary = None;
            let mut best = None::<(usize, &'static str, usize)>;
            for &candidate in many {
                let language = &LANGUAGES[candidate];
                if language.keywords.is_empty() && primary.is_none() {
                    primary = Some(candidate);
                }
                let score = language
                    .keywords
                    .iter()
                    .filter(|keyword| search.contains(**keyword))
                    .count();
                let better = match best {
                    Some((best_score, best_name, _)) => {
                        score > best_score || (score == best_score && language.name < best_name)
                    }
                    None => true,
                };
                if better {
                    best = Some((score, language.name, candidate));
                }
            }
            let (best_score, _, best_idx) = best.expect("ambiguous candidates are non-empty");
            if let Some(default_idx) = default_ambiguous_language(filename, many) {
                let required_score = ambiguous_language_override_score(filename);
                if best_score < required_score {
                    return Some(&LANGUAGES[default_idx]);
                }
            }
            if let Some(primary_idx) = primary {
                if best_score < 3 {
                    return Some(&LANGUAGES[primary_idx]);
                }
            }
            Some(&LANGUAGES[best_idx])
        }
    }
}

fn ambiguous_language_override_score(filename: &str) -> usize {
    match file_extension(filename).as_str() {
        "scl" => 3,
        _ => 1,
    }
}

fn default_ambiguous_language(filename: &str, candidates: &[usize]) -> Option<usize> {
    let extension = file_extension(filename);
    let preferred = match extension.as_str() {
        "heex" => "Phoenix LiveView",
        "scl" => "Scallop",
        "tt" => "Treetop",
        _ => return None,
    };
    candidates
        .iter()
        .copied()
        .find(|&idx| LANGUAGES[idx].name == preferred)
}

fn safe_prefix_boundary(contents: &str, max: usize) -> usize {
    let mut end = max.min(contents.len());
    while end > 0 && !contents.is_char_boundary(end) {
        end -= 1;
    }
    end
}

fn likely_shebang_candidate(filename: &str) -> bool {
    let dot_count = filename.matches('.').count();
    dot_count == 0 || (filename.starts_with('.') && dot_count == 1)
}

fn detect_shebang(contents: &str) -> Option<&'static Language> {
    let first = contents.lines().next()?;
    if !first.starts_with("#!") {
        return None;
    }
    let command = scan_shebang_command(first)?.to_ascii_lowercase();
    index()
        .shebang_to_language
        .get(command.as_str())
        .map(|&idx| &LANGUAGES[idx])
}

fn scan_shebang_command(line: &str) -> Option<&str> {
    let mut parts = line.trim_start_matches("#!").split_whitespace();
    let first = parts.next()?.rsplit('/').next()?;
    if first == "env" {
        parts.next()?.rsplit('/').next()
    } else {
        Some(first)
    }
}

fn file_extension(name: &str) -> String {
    let Some(last_dot) = name.rfind('.') else {
        return String::new();
    };
    if last_dot == 0 {
        return name.to_ascii_lowercase();
    }
    let ext = &name[last_dot + 1..];
    let stem = &name[..last_dot];
    if let Some(sub_dot) = stem.rfind('.') {
        if sub_dot != 0 {
            return format!("{}.{}", &stem[sub_dot + 1..], ext).to_ascii_lowercase();
        }
    }
    ext.to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_matches_go_behavior_for_multi_extensions() {
        assert_eq!(file_extension("foo.d.ts"), "d.ts");
        assert_eq!(file_extension("component.test.ts"), "test.ts");
        assert_eq!(file_extension(".bashrc"), ".bashrc");
        assert_eq!(file_extension("Dockerfile"), "");
    }

    #[test]
    fn no_dot_names_are_not_detected_as_extensions() {
        assert_eq!(detect(Path::new("build"), "x\n"), None);
        assert_eq!(detect(Path::new("PKGBUILD"), "x\n"), None);
        assert_eq!(detect(Path::new("settings"), "x\n"), None);
        assert_eq!(detect(Path::new("workspace"), "x\n"), None);
        assert_eq!(
            detect(Path::new("Dockerfile"), "x\n").map(|language| language.name),
            Some("Dockerfile")
        );
        assert_eq!(
            detect(Path::new("Makefile"), "x\n").map(|language| language.name),
            Some("Makefile")
        );
    }
}
