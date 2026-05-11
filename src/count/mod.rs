use std::collections::HashSet;

use crate::language::{Language, Quote};
use crate::model::FileStats;

#[derive(Debug, Clone, Copy)]
struct BlockState {
    start: &'static str,
    end: &'static str,
    depth: usize,
}

#[derive(Debug, Clone, Copy)]
struct QuoteState {
    quote: Quote,
    as_comment: bool,
}

#[derive(Debug, Default)]
struct ScanState {
    block: Option<BlockState>,
    quote: Option<QuoteState>,
}

#[derive(Debug, Default)]
struct LineScan {
    code: bool,
    comment: bool,
}

pub fn count_text(
    path: String,
    language_name: String,
    language: Option<&'static Language>,
    contents: &str,
    no_complexity: bool,
    compute_uloc: bool,
    compute_character: bool,
) -> FileStats {
    if !compute_uloc {
        match language.map(|language| language.name) {
            Some("C") => {
                return count_c_like(
                    path,
                    language_name,
                    contents,
                    no_complexity,
                    false,
                    compute_character,
                );
            }
            Some("C Header") => {
                return count_c_like(
                    path,
                    language_name,
                    contents,
                    no_complexity,
                    true,
                    compute_character,
                );
            }
            _ => {}
        }
    }

    let mut stats = FileStats {
        path,
        language: language_name,
        bytes: contents.len(),
        ..FileStats::default()
    };
    if compute_character {
        record_character_lengths(&mut stats, contents);
    }
    let mut unique_code = compute_uloc.then(HashSet::new);
    let mut state = ScanState::default();

    for line in contents.lines() {
        stats.lines += 1;
        let scan = if let Some(language) = language {
            scan_line(line, language, &mut state)
        } else {
            scan_generic_line(line)
        };

        if scan.code {
            stats.code += 1;
            if let Some(unique_code) = &mut unique_code {
                unique_code.insert(line.trim().to_string());
            }
            if !no_complexity {
                stats.complexity += language
                    .map(|language| complexity(line, language))
                    .unwrap_or_else(|| generic_complexity(line));
            }
        } else if scan.comment {
            stats.comments += 1;
        } else {
            stats.blanks += 1;
        }
    }

    if let Some(unique_code) = unique_code {
        stats.uloc = unique_code.len();
    }
    stats
}

fn count_c_like(
    path: String,
    language: String,
    contents: &str,
    no_complexity: bool,
    include_case_complexity: bool,
    compute_character: bool,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: contents.len(),
        ..FileStats::default()
    };
    if compute_character {
        record_character_lengths(&mut stats, contents);
    }
    if contents.is_empty() {
        return stats;
    }

    let bytes = contents.as_bytes();
    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut in_block = false;
    let mut in_string = false;
    let mut escaped = false;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            finish_c_like_line(
                &mut stats,
                &bytes[line_start..i],
                line_code || in_string,
                line_comment || in_block,
                no_complexity,
                include_case_complexity,
            );
            i += 1;
            line_start = i;
            line_code = in_string;
            line_comment = in_block;
            continue;
        }

        if in_block {
            line_comment = true;
            if starts_with_bytes(bytes, i, b"*/") {
                in_block = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if in_string {
            line_code = true;
            if escaped {
                escaped = false;
                i += 1;
            } else if bytes[i] == b'\\' {
                escaped = true;
                i += 1;
            } else if bytes[i] == b'"' {
                in_string = false;
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }

        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if starts_with_bytes(bytes, i, b"/*") {
            line_comment = true;
            in_block = true;
            i += 2;
            continue;
        }
        if starts_with_bytes(bytes, i, b"//") {
            line_comment = true;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'"' {
            line_code = true;
            in_string = true;
            escaped = false;
            i += 1;
            continue;
        }
        line_code = true;
        i += 1;
    }

    if line_start < bytes.len() {
        finish_c_like_line(
            &mut stats,
            &bytes[line_start..],
            line_code || in_string,
            line_comment || in_block,
            no_complexity,
            include_case_complexity,
        );
    }
    stats
}

fn record_character_lengths(stats: &mut FileStats, contents: &str) {
    if contents.is_empty() {
        return;
    }

    let trimmed = contents.trim_end_matches('\n');
    if trimmed.is_empty() {
        stats.line_length_count = 1;
        return;
    }

    for line in trimmed.split('\n') {
        let len = line.len();
        stats.max_line_length = stats.max_line_length.max(len);
        stats.line_length_sum += len;
        stats.line_length_count += 1;
    }
}

fn finish_c_like_line(
    stats: &mut FileStats,
    line: &[u8],
    code: bool,
    comment: bool,
    no_complexity: bool,
    include_case_complexity: bool,
) {
    stats.lines += 1;
    if code {
        stats.code += 1;
        if !no_complexity {
            stats.complexity += c_family_complexity(line, include_case_complexity);
        }
    } else if comment {
        stats.comments += 1;
    } else {
        stats.blanks += 1;
    }
}

fn scan_generic_line(line: &str) -> LineScan {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        LineScan::default()
    } else {
        LineScan {
            code: true,
            comment: false,
        }
    }
}

fn scan_line(line: &str, language: &'static Language, state: &mut ScanState) -> LineScan {
    if line.trim().is_empty() {
        if state.block.is_some() || state.quote.is_some_and(|quote| quote.as_comment) {
            return LineScan {
                code: false,
                comment: true,
            };
        }
        if state.quote.is_some() {
            return LineScan {
                code: true,
                comment: false,
            };
        }
        return LineScan::default();
    }

    if state.block.is_none() && state.quote.is_none() && !contains_syntax_marker(line, language) {
        return LineScan {
            code: true,
            comment: false,
        };
    }

    let mut scan = LineScan::default();
    let mut i = 0usize;
    while i < line.len() {
        if let Some(block) = state.block {
            scan.comment = true;
            if language.nested_multiline && line[i..].starts_with(block.start) {
                state.block = Some(BlockState {
                    depth: block.depth + 1,
                    ..block
                });
                i += block.start.len();
            } else if line[i..].starts_with(block.end) {
                let next_depth = block.depth.saturating_sub(1);
                state.block = (next_depth > 0).then_some(BlockState {
                    depth: next_depth,
                    ..block
                });
                i += block.end.len();
            } else {
                i += next_char_len(line, i);
            }
            continue;
        }

        if let Some(active) = state.quote {
            if active.as_comment {
                scan.comment = true;
            } else {
                scan.code = true;
            }
            if active.quote.end == "\n" {
                state.quote = None;
                i = line.len();
            } else if line[i..].starts_with(active.quote.end) && !is_escaped(line, i, active.quote)
            {
                state.quote = None;
                i += active.quote.end.len();
            } else {
                i += next_char_len(line, i);
            }
            continue;
        }

        let rest = &line[i..];
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }

        if let Some(&(start, end)) = starts_with_pair(rest, language.multi_line) {
            scan.comment = true;
            i += start.len();
            state.block = Some(BlockState {
                start,
                end,
                depth: 1,
            });
            continue;
        }

        if starts_with_any(rest, language.line_comments).is_some() {
            scan.comment = true;
            break;
        }

        if let Some(quote) = starts_with_quote(rest, language.quotes) {
            let as_comment = quote.doc_string && !scan.code && line[..i].trim().is_empty();
            if as_comment {
                scan.comment = true;
            } else {
                scan.code = true;
            }
            i += quote.start.len();
            if quote.end == "\n" {
                i = line.len();
            } else if let Some(end_offset) = find_quote_end(&line[i..], quote) {
                i += end_offset + quote.end.len();
            } else {
                state.quote = Some(QuoteState { quote, as_comment });
            }
            continue;
        }

        scan.code = true;
        i += ch.len_utf8();
    }

    scan
}

fn contains_syntax_marker(line: &str, language: &Language) -> bool {
    language
        .line_comments
        .iter()
        .chain(language.multi_line.iter().map(|(start, _)| start))
        .chain(language.quotes.iter().map(|quote| &quote.start))
        .any(|marker| !marker.is_empty() && line.contains(marker))
}

fn starts_with_any<'a>(text: &str, needles: &'a [&'static str]) -> Option<&'a str> {
    needles
        .iter()
        .copied()
        .filter(|needle| !needle.is_empty())
        .find(|needle| text.starts_with(*needle))
}

fn starts_with_pair<'a>(
    text: &str,
    pairs: &'a [(&'static str, &'static str)],
) -> Option<&'a (&'static str, &'static str)> {
    pairs
        .iter()
        .filter(|(start, _)| !start.is_empty())
        .find(|(start, _)| text.starts_with(*start))
}

fn starts_with_quote(text: &str, quotes: &'static [Quote]) -> Option<Quote> {
    quotes
        .iter()
        .copied()
        .filter(|quote| !quote.start.is_empty() && !quote.end.is_empty())
        .find(|quote| text.starts_with(quote.start))
}

fn find_quote_end(text: &str, quote: Quote) -> Option<usize> {
    let mut offset = 0usize;
    while offset < text.len() {
        if text[offset..].starts_with(quote.end) && !is_escaped(text, offset, quote) {
            return Some(offset);
        }
        offset += next_char_len(text, offset);
    }
    None
}

fn is_escaped(text: &str, offset: usize, quote: Quote) -> bool {
    if quote.ignore_escape || offset == 0 {
        return false;
    }
    let mut slashes = 0usize;
    for byte in text[..offset].bytes().rev() {
        if byte == b'\\' {
            slashes += 1;
        } else {
            break;
        }
    }
    slashes % 2 == 1
}

fn next_char_len(text: &str, offset: usize) -> usize {
    text[offset..]
        .chars()
        .next()
        .map(char::len_utf8)
        .unwrap_or(1)
}

fn complexity(line: &str, language: &Language) -> usize {
    match language.name {
        "C" => return c_family_complexity(line.as_bytes(), false),
        "C Header" => return c_family_complexity(line.as_bytes(), true),
        _ => {}
    }

    let base = language
        .complexity_checks
        .iter()
        .map(|needle| count_occurrences(line, needle))
        .sum::<usize>();
    let postfix = language
        .complexity_checks_postfix
        .iter()
        .map(|needle| count_occurrences(line, needle))
        .sum::<usize>();
    let excludes = language
        .complexity_checks_postfix_excludes
        .iter()
        .map(|needle| count_occurrences(line, needle))
        .sum::<usize>();
    base + postfix.saturating_sub(excludes)
}

fn c_family_complexity(bytes: &[u8], include_case: bool) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let matched = match bytes[i] {
            b's' if starts_with_bytes(bytes, i, b"switch ")
                || starts_with_bytes(bytes, i, b"switch(") =>
            {
                6
            }
            b'w' if starts_with_bytes(bytes, i, b"while ")
                || starts_with_bytes(bytes, i, b"while(") =>
            {
                6
            }
            b'c' if include_case && starts_with_bytes(bytes, i, b"case ") => 5,
            b'e' if starts_with_bytes(bytes, i, b"else ")
                || starts_with_bytes(bytes, i, b"else{") =>
            {
                5
            }
            b'f' if starts_with_bytes(bytes, i, b"for ")
                || starts_with_bytes(bytes, i, b"for(") =>
            {
                4
            }
            b'i' if starts_with_bytes(bytes, i, b"if ") || starts_with_bytes(bytes, i, b"if(") => 3,
            b'|' if starts_with_bytes(bytes, i, b"|| ") => 3,
            b'&' if starts_with_bytes(bytes, i, b"&& ") => 3,
            b'!' if starts_with_bytes(bytes, i, b"!= ") => 3,
            b'=' if starts_with_bytes(bytes, i, b"== ") => 3,
            _ => 0,
        };
        if matched == 0 {
            i += 1;
        } else {
            count += 1;
            i += matched;
        }
    }
    count
}

fn starts_with_bytes(haystack: &[u8], offset: usize, needle: &[u8]) -> bool {
    haystack
        .get(offset..offset.saturating_add(needle.len()))
        .is_some_and(|candidate| candidate == needle)
}

fn generic_complexity(line: &str) -> usize {
    [
        " if ", "if(", " for ", "for(", " while ", "while(", " match ", " case ", "&&", "||",
    ]
    .iter()
    .filter(|needle| line.contains(**needle))
    .count()
}

fn count_occurrences(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    text.match_indices(needle).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language;

    #[test]
    fn c_preprocessor_is_code_not_comment() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "#include <stdio.h>\n// comment\n/* block */\nint main() { return 0; }\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.code, 2);
        assert_eq!(stats.comments, 2);
    }
}
