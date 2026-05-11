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
    complexity: usize,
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
            scan_line(line, language, &mut state, !no_complexity)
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
                    .map(|_| scan.complexity)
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
    let mut line_complexity = 0usize;
    let mut code_segment_start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            if !in_block && !in_string {
                line_complexity +=
                    c_family_complexity(&bytes[code_segment_start..i], include_case_complexity);
            }
            finish_c_like_line(
                &mut stats,
                line_code || in_string,
                line_comment || in_block,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            code_segment_start = i;
            line_code = in_string;
            line_comment = in_block;
            line_complexity = 0;
            escaped = false;
            continue;
        }

        if in_block {
            line_comment = true;
            if starts_with_bytes(bytes, i, b"*/") {
                in_block = false;
                i += 2;
                code_segment_start = i;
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
                code_segment_start = i;
            } else {
                i += 1;
            }
            continue;
        }

        if is_c_horizontal_space(bytes[i]) {
            i += 1;
            continue;
        }
        if starts_with_bytes(bytes, i, b"/*") {
            line_complexity +=
                c_family_complexity(&bytes[code_segment_start..i], include_case_complexity);
            line_comment = true;
            in_block = true;
            i += 2;
            continue;
        }
        if starts_with_bytes(bytes, i, b"//") {
            line_complexity +=
                c_family_complexity(&bytes[code_segment_start..i], include_case_complexity);
            line_comment = true;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            code_segment_start = i;
            continue;
        }
        if bytes[i] == b'"' && !is_escaped_c_quote_start(bytes, i) {
            line_complexity +=
                c_family_complexity(&bytes[code_segment_start..i], include_case_complexity);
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
        if !in_block && !in_string {
            line_complexity +=
                c_family_complexity(&bytes[code_segment_start..], include_case_complexity);
        }
        finish_c_like_line(
            &mut stats,
            line_code || in_string,
            line_comment || in_block,
            line_complexity,
            no_complexity,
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
    code: bool,
    comment: bool,
    complexity: usize,
    no_complexity: bool,
) {
    stats.lines += 1;
    if code {
        stats.code += 1;
        if !no_complexity {
            stats.complexity += complexity;
        }
    } else if comment {
        stats.comments += 1;
    } else {
        stats.blanks += 1;
    }
}

fn scan_generic_line(line: &str) -> LineScan {
    if is_original_blank_line(line) {
        LineScan::default()
    } else {
        LineScan {
            code: true,
            comment: false,
            complexity: 0,
        }
    }
}

fn scan_line(
    line: &str,
    language: &'static Language,
    state: &mut ScanState,
    compute_complexity: bool,
) -> LineScan {
    if is_original_blank_line(line) {
        if state.block.is_some() || state.quote.is_some_and(|quote| quote.as_comment) {
            return LineScan {
                code: false,
                comment: true,
                complexity: 0,
            };
        }
        if state.quote.is_some() {
            return LineScan {
                code: true,
                comment: false,
                complexity: 0,
            };
        }
        return LineScan::default();
    }

    if state.block.is_none() && state.quote.is_none() && !contains_syntax_marker(line, language) {
        return LineScan {
            code: true,
            comment: false,
            complexity: if compute_complexity {
                complexity(line, language)
            } else {
                0
            },
        };
    }

    let mut scan = LineScan::default();
    let mut code_segment_start = None::<usize>;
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
                if state.block.is_none() {
                    code_segment_start = Some(i);
                }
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
                code_segment_start = Some(i);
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
            add_complexity_segment(
                line,
                &mut scan,
                language,
                compute_complexity,
                code_segment_start.take(),
                i,
            );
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
            add_complexity_segment(
                line,
                &mut scan,
                language,
                compute_complexity,
                code_segment_start.take(),
                i,
            );
            scan.comment = true;
            break;
        }

        if let Some(quote) = starts_with_quote(rest, language.quotes)
            .filter(|quote| !is_escaped_quote_start(line, i, *quote))
        {
            add_complexity_segment(
                line,
                &mut scan,
                language,
                compute_complexity,
                code_segment_start.take(),
                i,
            );
            let as_comment = quote.doc_string && !scan.code && line[..i].trim().is_empty();
            if as_comment {
                scan.comment = true;
            } else {
                scan.code = true;
            }
            i += quote_start_advance(quote);
            if quote.end == "\n" {
                i = line.len();
            } else if let Some(end_offset) = find_quote_end(&line[i..], quote) {
                i += end_offset + quote.end.len();
                code_segment_start = Some(i);
            } else {
                state.quote = Some(QuoteState { quote, as_comment });
            }
            continue;
        }

        code_segment_start.get_or_insert(i);
        scan.code = true;
        i += ch.len_utf8();
    }

    add_complexity_segment(
        line,
        &mut scan,
        language,
        compute_complexity,
        code_segment_start,
        line.len(),
    );
    scan
}

fn is_original_blank_line(line: &str) -> bool {
    line.bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
}

fn add_complexity_segment(
    line: &str,
    scan: &mut LineScan,
    language: &Language,
    compute_complexity: bool,
    start: Option<usize>,
    end: usize,
) {
    if !compute_complexity {
        return;
    }
    let Some(start) = start else {
        return;
    };
    if start < end {
        scan.complexity += complexity(&line[start..end], language);
    }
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

fn is_escaped_quote_start(text: &str, offset: usize, quote: Quote) -> bool {
    if offset == 0 || text.as_bytes().get(offset - 1) != Some(&b'\\') {
        return false;
    }
    matches!(quote.start.as_bytes().first(), Some(b'"' | b'\''))
        || matches!(
            quote.start.as_bytes(),
            [b'\\', b'"', ..] | [b'\\', b'\'', ..]
        )
}

fn quote_start_advance(quote: Quote) -> usize {
    if quote.ignore_escape || quote.doc_string {
        quote.start.len()
    } else {
        quote.start.chars().next().map(char::len_utf8).unwrap_or(1)
    }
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

    let base = count_prefix_boundary_matches_once_per_offset(line, language.complexity_checks);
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
        let prefix_boundary = i == 0 || bytes[i - 1].is_ascii_whitespace();
        let matched = match bytes[i] {
            b's' if prefix_boundary
                && (starts_with_bytes(bytes, i, b"switch ")
                    || starts_with_bytes(bytes, i, b"switch(")) =>
            {
                6
            }
            b'w' if prefix_boundary
                && (starts_with_bytes(bytes, i, b"while ")
                    || starts_with_bytes(bytes, i, b"while(")) =>
            {
                6
            }
            b'c' if prefix_boundary && include_case && starts_with_bytes(bytes, i, b"case ") => 5,
            b'e' if prefix_boundary && starts_with_bytes(bytes, i, b"else ") => 5,
            b'f' if prefix_boundary
                && (starts_with_bytes(bytes, i, b"for ")
                    || starts_with_bytes(bytes, i, b"for(")) =>
            {
                4
            }
            b'i' if prefix_boundary
                && (starts_with_bytes(bytes, i, b"if ") || starts_with_bytes(bytes, i, b"if(")) =>
            {
                3
            }
            b'|' if prefix_boundary && starts_with_bytes(bytes, i, b"|| ") => 3,
            b'&' if prefix_boundary && starts_with_bytes(bytes, i, b"&& ") => 3,
            b'!' if prefix_boundary && starts_with_bytes(bytes, i, b"!= ") => 3,
            b'=' if prefix_boundary && starts_with_bytes(bytes, i, b"== ") => 3,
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

fn is_c_horizontal_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r')
}

fn is_escaped_c_quote_start(bytes: &[u8], offset: usize) -> bool {
    offset > 0 && bytes[offset - 1] == b'\\'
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

fn count_prefix_boundary_matches_once_per_offset(text: &str, needles: &[&str]) -> usize {
    if needles.is_empty() {
        return 0;
    }
    let bytes = text.as_bytes();
    (0..bytes.len())
        .filter(|index| {
            (*index == 0
                || bytes
                    .get(index - 1)
                    .is_some_and(|byte| is_original_whitespace_byte(*byte)))
                && go_trie_style_match_at(bytes, *index, needles)
        })
        .count()
}

fn go_trie_style_match_at(text: &[u8], offset: usize, needles: &[&str]) -> bool {
    let mut depth = 0usize;
    let mut terminal = false;
    loop {
        let Some(current) = text.get(offset + depth).copied() else {
            return terminal;
        };
        let prefix = &text[offset..offset + depth];
        let mut has_child = false;
        let mut next_terminal = false;
        for needle in needles.iter().filter(|needle| !needle.is_empty()) {
            let needle = needle.as_bytes();
            if needle.len() > depth && needle[..depth] == *prefix && needle[depth] == current {
                has_child = true;
                next_terminal |= needle.len() == depth + 1;
            }
        }
        if !has_child {
            return terminal;
        }
        terminal = next_terminal;
        depth += 1;
    }
}

fn is_original_whitespace_byte(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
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

    #[test]
    fn c_escaped_quote_character_does_not_span_following_blank_lines() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "int main(void) {\n\tputchar('\\\"');\n\n\treturn 0;\n}\n",
            true,
            false,
            false,
        );
        assert_eq!(stats.lines, 5);
        assert_eq!(stats.code, 4);
        assert_eq!(stats.comments, 0);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn c_backslash_prefixed_quote_does_not_reopen_string_after_recovery() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "char *s = \"\nnext_char = strpbrk(address, \" \\t\\\\\");\n\n/* Enough room. */\n",
            true,
            false,
            false,
        );
        assert_eq!(stats.lines, 4);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn c_multiline_backslash_string_closes_on_following_quote() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "asm volatile (\"\\\nexit;\\\n\"\t:\n\t: __clobber_all);\n}\n\n/* next */\n",
            true,
            false,
            false,
        );
        assert_eq!(stats.lines, 7);
        assert_eq!(stats.code, 5);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn c_complexity_ignores_multiline_string_contents() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "int x(void) {\n\tasm volatile (\"\\\n\tif r0 == 0 goto l0;\\\n\t\" :);\n\tif (x) return 1;\n}\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 6);
        assert_eq!(stats.code, 6);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn c_complexity_requires_original_prefix_boundary() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "int aif (void) { return 0; }\nint y(void) { if (x) return 1; }\nint z(void) { a && b; c|| d; c || d; }\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 3);
        assert_eq!(stats.complexity, 3);
    }

    #[test]
    fn generated_language_complexity_requires_prefix_boundary() {
        let lang = language::language_by_name("Assembly").unwrap();
        let stats = count_text(
            "x.s".to_string(),
            "Assembly".to_string(),
            Some(lang),
            "label_if value\n if value\nwhile loop\nmeanwhile loop\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 4);
        assert_eq!(stats.code, 4);
        assert_eq!(stats.complexity, 2);
    }

    #[test]
    fn generated_language_complexity_ignores_inline_comments() {
        let lang = language::language_by_name("Assembly").unwrap();
        let stats = count_text(
            "x.s".to_string(),
            "Assembly".to_string(),
            Some(lang),
            "move d0,d1 ; if comment for while\n; if pure comment\nlabel_if move\n if real\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 4);
        assert_eq!(stats.code, 3);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn escaped_generic_quotes_do_not_start_multiline_strings() {
        let lang = language::language_by_name("Perl").unwrap();
        let stats = count_text(
            "x.pl".to_string(),
            "Perl".to_string(),
            Some(lang),
            "my @x = $text =~ m$[\\\"\\']+$g;\n\n# after regex\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 1);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn double_escaped_quote_tokens_do_not_start_strings() {
        let lang = language::language_by_name("Shell").unwrap();
        let stats = count_text(
            "x.sh".to_string(),
            "Shell".to_string(),
            Some(lang),
            "ADDNOTE=\\\\\"# text\\\\\"\n\n# after\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 1);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn generic_form_feed_line_counts_as_code_like_original() {
        let stats = count_text(
            "x.txt".to_string(),
            "Plain Text".to_string(),
            None,
            "text\n\u{0c}\n \t\r\n",
            true,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn overlapping_complexity_markers_count_once_per_offset() {
        let sieve = language::language_by_name("Sieve").unwrap();
        let sieve_stats = count_text(
            "x.sieve".to_string(),
            "Sieve".to_string(),
            Some(sieve),
            "if allof(\n",
            false,
            false,
            false,
        );
        assert_eq!(sieve_stats.complexity, 2);

        let algol = language::language_by_name("Algol 68").unwrap();
        let algol_stats = count_text(
            "x.a68".to_string(),
            "Algol 68".to_string(),
            Some(algol),
            "IF l IS NOT NIL THEN NIL\n",
            false,
            false,
            false,
        );
        assert_eq!(algol_stats.complexity, 2);

        let algol_short_prefix_stats = count_text(
            "x.a68".to_string(),
            "Algol 68".to_string(),
            Some(algol),
            "IF l IS NIL THEN NIL\n",
            false,
            false,
            false,
        );
        assert_eq!(algol_short_prefix_stats.complexity, 1);

        let terraform = language::language_by_name("Terraform").unwrap();
        let terraform_stats = count_text(
            "x.tf".to_string(),
            "Terraform".to_string(),
            Some(terraform),
            "for_each = toset(local.map)\n",
            false,
            false,
            false,
        );
        assert_eq!(terraform_stats.complexity, 1);
    }

    #[test]
    fn non_literal_multibyte_quote_starts_advance_like_original() {
        let lang = language::language_by_name("Vala").unwrap();
        let stats = count_text(
            "x.vala".to_string(),
            "Vala".to_string(),
            Some(lang),
            concat!(
                "foreach (var i in arr) {\n",
                "foreach (var j in arr[0:i]) {\n",
                "stdout.printf(@\"$j * $i = $n \");\n",
                "}\n",
                "stdout.printf(\"\\n\");\n",
                "}\n",
                "stdout.printf(\"\"\"\n",
                "Test for \"verbatim strings\".\n",
            ),
            false,
            false,
            false,
        );
        assert_eq!(stats.complexity, 3);
    }

    #[test]
    fn c_else_without_space_before_brace_is_not_complexity() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "else{\n} else {\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 2);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn c_form_feed_line_counts_as_code_like_original() {
        let lang = language::language_by_name("C").unwrap();
        let stats = count_text(
            "x.c".to_string(),
            "C".to_string(),
            Some(lang),
            "int x;\n\u{0c}\n\t\n",
            true,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.comments, 0);
        assert_eq!(stats.blanks, 1);
    }
}
