use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::config::RunConfig;

#[derive(Debug, Clone)]
pub(super) struct IgnoreRule {
    pub(super) base: PathBuf,
    pub(super) pattern: String,
    pub(super) negated: bool,
    pub(super) directory_only: bool,
    pub(super) anchored: bool,
    pub(super) has_slash: bool,
    pub(super) has_wildcard: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct IgnoreRules {
    pub(super) rules: Vec<IgnoreRule>,
    pub(super) exact_file: HashMap<String, Vec<usize>>,
    pub(super) wildcard_file: Vec<usize>,
    pub(super) unanchored_file_negations: Vec<usize>,
    pub(super) path_or_dir: Vec<usize>,
    pub(super) has_directory_rules: bool,
}

impl IgnoreRules {
    fn add_rule(&mut self, rule: IgnoreRule) {
        let index = self.rules.len();
        if rule.directory_only {
            self.has_directory_rules = true;
        }
        if !rule.directory_only && !rule.anchored && !rule.has_slash {
            if rule.negated {
                self.unanchored_file_negations.push(index);
            }
            if rule.has_wildcard {
                self.wildcard_file.push(index);
            } else {
                self.exact_file
                    .entry(rule.pattern.clone())
                    .or_default()
                    .push(index);
            }
        } else {
            self.path_or_dir.push(index);
        }
        self.rules.push(rule);
    }
}

pub(super) fn read_ignore_files_from_entries(
    dir: &Path,
    entries: &[fs::DirEntry],
    config: &RunConfig,
    parent: &Arc<IgnoreRules>,
) -> Arc<IgnoreRules> {
    if !config.use_gitignore
        && !config.use_ignore
        && !config.use_scc_ignore
        && !config.use_gitmodule
    {
        return Arc::clone(parent);
    }

    let mut rules = None::<IgnoreRules>;
    for (enabled, name) in [
        (config.use_gitignore, ".gitignore"),
        (config.use_ignore, ".ignore"),
        (config.use_scc_ignore, ".sccignore"),
    ] {
        if !enabled {
            continue;
        }
        let Some(entry) = entries
            .iter()
            .find(|entry| entry.file_name().to_str() == Some(name))
        else {
            continue;
        };
        if entry
            .file_type()
            .map(|file_type| !file_type.is_file())
            .unwrap_or(true)
        {
            continue;
        }
        let path = entry.path();
        let Ok(contents) = fs::read_to_string(path) else {
            continue;
        };
        for line in contents.lines() {
            if let Some(rule) = parse_ignore_rule(dir, line) {
                rules
                    .get_or_insert_with(|| (**parent).clone())
                    .add_rule(rule);
            }
        }
    }

    if config.use_gitmodule {
        if let Some(entry) = entries
            .iter()
            .find(|entry| entry.file_name().to_str() == Some(".gitmodules"))
        {
            if entry
                .file_type()
                .map(|file_type| file_type.is_file())
                .unwrap_or(false)
            {
                if let Ok(contents) = fs::read_to_string(entry.path()) {
                    for module_path in extract_gitmodule_paths(&contents) {
                        let Some(rule) = gitmodule_rule(dir, module_path) else {
                            continue;
                        };
                        rules
                            .get_or_insert_with(|| (**parent).clone())
                            .add_rule(rule);
                    }
                }
            }
        }
    }

    rules.map(Arc::new).unwrap_or_else(|| Arc::clone(parent))
}

fn extract_gitmodule_paths(contents: &str) -> impl Iterator<Item = &str> {
    contents.lines().filter_map(|line| {
        let trimmed_start = line.trim_start();
        let rest = trimmed_start.strip_prefix("path")?.trim_start();
        let value = rest.strip_prefix('=')?.trim();
        (!value.is_empty()).then_some(value)
    })
}

fn gitmodule_rule(base: &Path, module_path: &str) -> Option<IgnoreRule> {
    let pattern = module_path.trim().trim_matches('/').replace('\\', "/");
    if pattern.is_empty() {
        return None;
    }
    Some(IgnoreRule {
        base: base.to_path_buf(),
        has_slash: pattern.contains('/'),
        has_wildcard: has_ignore_wildcard(&pattern),
        pattern,
        negated: false,
        directory_only: true,
        anchored: false,
    })
}

fn parse_ignore_rule(base: &Path, line: &str) -> Option<IgnoreRule> {
    let line = trim_unescaped_trailing_spaces(line.trim_start());
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut pattern = unescape_ignore_pattern(line);
    let negated = pattern.starts_with('!');
    if negated {
        pattern = pattern[1..].trim().to_string();
    }
    let anchored = pattern.starts_with('/');
    pattern = pattern.trim_start_matches('/').to_string();
    let directory_only = pattern.ends_with('/');
    pattern = pattern.trim_end_matches('/').to_string();
    if pattern.is_empty() {
        return None;
    }
    let pattern = pattern.replace('\\', "/");
    Some(IgnoreRule {
        base: base.to_path_buf(),
        has_slash: pattern.contains('/'),
        has_wildcard: has_ignore_wildcard(&pattern),
        pattern,
        negated,
        directory_only,
        anchored,
    })
}

fn unescape_ignore_pattern(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else {
            out.push(ch);
        }
    }
    if escaped {
        out.push('\\');
    }
    out
}

fn trim_unescaped_trailing_spaces(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == b' ' {
        let mut backslashes = 0usize;
        let mut cursor = end - 1;
        while cursor > 0 && bytes[cursor - 1] == b'\\' {
            backslashes += 1;
            cursor -= 1;
        }
        if backslashes % 2 == 1 {
            break;
        }
        end -= 1;
    }
    &line[..end]
}

fn has_ignore_wildcard(pattern: &str) -> bool {
    pattern
        .bytes()
        .any(|byte| matches!(byte, b'*' | b'?' | b'['))
}

pub(super) fn is_suppressed_ignore_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|x| x.to_str())
        .map(|name| {
            let name = name.to_ascii_lowercase();
            name == ".gitignore" || name == ".ignore"
        })
        .unwrap_or(false)
}

pub(super) fn is_ignored_path(path: &Path, is_dir: bool, rules: &IgnoreRules) -> bool {
    let mut matched = None::<usize>;
    if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
        if let Some(indices) = rules.exact_file.get(name) {
            matched = indices.last().copied();
        }
        for &index in &rules.wildcard_file {
            let rule = &rules.rules[index];
            if pattern_matches(rule, name) {
                matched = Some(matched.map_or(index, |current| current.max(index)));
            }
        }
    }

    let mut relative_cache = Vec::<(PathBuf, String)>::new();
    for &index in &rules.unanchored_file_negations {
        let rule = &rules.rules[index];
        let Some(relative) = cached_relative_to_slash(path, &rule.base, &mut relative_cache) else {
            continue;
        };
        if relative
            .split('/')
            .any(|component| pattern_matches(rule, component))
        {
            matched = Some(matched.map_or(index, |current| current.max(index)));
        }
    }
    for &index in &rules.path_or_dir {
        let rule = &rules.rules[index];
        let Some(relative) = cached_relative_to_slash(path, &rule.base, &mut relative_cache) else {
            continue;
        };
        if ignore_rule_matches_relative(rule, relative, is_dir) {
            matched = Some(matched.map_or(index, |current| current.max(index)));
        }
    }

    matched
        .map(|index| !rules.rules[index].negated)
        .unwrap_or(false)
}

fn cached_relative_to_slash<'a>(
    path: &Path,
    base: &Path,
    cache: &'a mut Vec<(PathBuf, String)>,
) -> Option<&'a str> {
    if let Some(index) = cache
        .iter()
        .position(|(cached_base, _)| cached_base == base)
    {
        return Some(cache[index].1.as_str());
    }
    let Ok(relative) = path.strip_prefix(base) else {
        return None;
    };
    let relative = path_to_slash(relative);
    if relative.is_empty() {
        return None;
    }
    cache.push((base.to_path_buf(), relative));
    cache.last().map(|(_, relative)| relative.as_str())
}

fn ignore_rule_matches_relative(rule: &IgnoreRule, relative: &str, is_dir: bool) -> bool {
    if !rule.directory_only && !rule.anchored && !rule.has_slash {
        return false;
    }

    if rule.directory_only {
        return directory_rule_matches(rule, relative, is_dir);
    }

    if rule.anchored || rule.has_slash {
        if pattern_matches(rule, relative) {
            return true;
        }
        if rule.negated {
            let mut end = relative.len();
            while let Some(next_end) = relative[..end].rfind('/') {
                end = next_end;
                if pattern_matches(rule, &relative[..end]) {
                    return true;
                }
            }
        }
        return false;
    }
    false
}

fn directory_rule_matches(rule: &IgnoreRule, relative: &str, is_dir: bool) -> bool {
    if rule.anchored || rule.has_slash {
        if !rule.has_wildcard {
            return relative == rule.pattern
                || relative
                    .strip_prefix(&rule.pattern)
                    .is_some_and(|suffix| suffix.starts_with('/'));
        }
        let mut end = relative.len();
        if is_dir && pattern_matches(rule, &relative[..end]) {
            return true;
        }
        loop {
            let Some(next_end) = relative[..end].rfind('/') else {
                return false;
            };
            end = next_end;
            if pattern_matches(rule, &relative[..end]) {
                return true;
            }
        }
    }

    let mut components = relative.split('/').peekable();
    while let Some(component) = components.next() {
        let is_last = components.peek().is_none();
        if pattern_matches(rule, component) && (is_dir || !is_last) {
            return true;
        }
    }
    false
}

fn path_to_slash(path: &Path) -> String {
    let mut out = String::new();
    for component in path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .filter(|component| !component.is_empty())
    {
        if !out.is_empty() {
            out.push('/');
        }
        out.push_str(component);
    }
    out
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    if !pattern.as_bytes().contains(&b'?') && !pattern.as_bytes().contains(&b'[') {
        let mut stars = pattern.match_indices('*');
        if let Some((star, _)) = stars.next() {
            if stars.next().is_none() {
                let (prefix, suffix) = pattern.split_at(star);
                let suffix = &suffix[1..];
                let middle_start = prefix.len();
                let middle_end = text.len().saturating_sub(suffix.len());
                return text.len() >= prefix.len() + suffix.len()
                    && text.starts_with(prefix)
                    && text.ends_with(suffix)
                    && !text.as_bytes()[middle_start..middle_end].contains(&b'/');
            }
        }
    }

    let pattern = pattern.as_bytes();
    let text = text.as_bytes();
    let mut memo = vec![vec![None; text.len() + 1]; pattern.len() + 1];
    wildcard_match_from(pattern, text, 0, 0, &mut memo)
}

fn wildcard_match_from(
    pattern: &[u8],
    text: &[u8],
    p_index: usize,
    t_index: usize,
    memo: &mut [Vec<Option<bool>>],
) -> bool {
    if let Some(value) = memo[p_index][t_index] {
        return value;
    }
    let matched = if p_index == pattern.len() {
        t_index == text.len()
    } else {
        match pattern[p_index] {
            b'*' => {
                if pattern.get(p_index + 1) == Some(&b'*') {
                    let after_double_star = p_index + 2;
                    if pattern.get(after_double_star) == Some(&b'/') {
                        let zero_directories = wildcard_match_from(
                            pattern,
                            text,
                            after_double_star + 1,
                            t_index,
                            memo,
                        );
                        zero_directories
                            || text[t_index..].iter().enumerate().any(|(offset, byte)| {
                                *byte == b'/'
                                    && wildcard_match_from(
                                        pattern,
                                        text,
                                        p_index,
                                        t_index + offset + 1,
                                        memo,
                                    )
                            })
                    } else {
                        wildcard_match_from(pattern, text, after_double_star, t_index, memo)
                            || (t_index < text.len()
                                && wildcard_match_from(pattern, text, p_index, t_index + 1, memo))
                    }
                } else {
                    wildcard_match_from(pattern, text, p_index + 1, t_index, memo)
                        || (t_index < text.len()
                            && text[t_index] != b'/'
                            && wildcard_match_from(pattern, text, p_index, t_index + 1, memo))
                }
            }
            b'?' => {
                t_index < text.len()
                    && text[t_index] != b'/'
                    && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
            }
            b'[' => {
                if let Some((next_index, class_matched)) =
                    match_character_class(pattern, p_index, text.get(t_index).copied())
                {
                    class_matched
                        && text.get(t_index) != Some(&b'/')
                        && wildcard_match_from(pattern, text, next_index, t_index + 1, memo)
                } else {
                    t_index < text.len()
                        && text[t_index] == b'['
                        && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
                }
            }
            byte => {
                t_index < text.len()
                    && text[t_index] == byte
                    && wildcard_match_from(pattern, text, p_index + 1, t_index + 1, memo)
            }
        }
    };
    memo[p_index][t_index] = Some(matched);
    matched
}

fn match_character_class(
    pattern: &[u8],
    start: usize,
    text_byte: Option<u8>,
) -> Option<(usize, bool)> {
    let mut end = start + 1;
    while end < pattern.len() && pattern[end] != b']' {
        end += 1;
    }
    if end == pattern.len() || end == start + 1 {
        return None;
    }
    let text_byte = text_byte?;
    let mut cursor = start + 1;
    let negated = matches!(pattern.get(cursor), Some(b'!' | b'^'));
    if negated {
        cursor += 1;
    }

    let mut matched = false;
    while cursor < end {
        if cursor + 2 < end && pattern[cursor + 1] == b'-' {
            let low = pattern[cursor];
            let high = pattern[cursor + 2];
            let (low, high) = if low <= high {
                (low, high)
            } else {
                (high, low)
            };
            matched |= (low..=high).contains(&text_byte);
            cursor += 3;
        } else {
            matched |= pattern[cursor] == text_byte;
            cursor += 1;
        }
    }
    Some((end + 1, if negated { !matched } else { matched }))
}

fn pattern_matches(rule: &IgnoreRule, text: &str) -> bool {
    if rule.has_wildcard {
        wildcard_match(&rule.pattern, text)
    } else {
        rule.pattern == text
    }
}
