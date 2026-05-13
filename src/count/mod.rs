use std::collections::HashSet;

use crate::language::{Language, Quote};
use crate::model::FileStats;

#[derive(Debug, Clone)]
struct BlockState {
    start: &'static str,
    end: BlockEnd,
    depth: usize,
}

#[derive(Debug, Clone)]
enum BlockEnd {
    Static(&'static str),
    Dynamic(String),
}

impl BlockEnd {
    fn as_str(&self) -> &str {
        match self {
            Self::Static(end) => end,
            Self::Dynamic(end) => end.as_str(),
        }
    }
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

#[derive(Debug, Clone, Copy)]
enum CStyleComplexity {
    C { include_case: bool },
    Cpp,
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
            Some("Go") => {
                return count_go(
                    path,
                    language_name,
                    contents.as_bytes(),
                    no_complexity,
                    compute_character.then_some(contents),
                );
            }
            Some("Python") => {
                return count_python(
                    path,
                    language_name,
                    contents.as_bytes(),
                    no_complexity,
                    compute_character.then_some(contents),
                );
            }
            Some("C") => {
                return count_c_like(
                    path,
                    language_name,
                    contents.as_bytes(),
                    no_complexity,
                    CStyleComplexity::C {
                        include_case: false,
                    },
                    compute_character.then_some(contents),
                );
            }
            Some("C Header") => {
                return count_c_like(
                    path,
                    language_name,
                    contents.as_bytes(),
                    no_complexity,
                    CStyleComplexity::C { include_case: true },
                    compute_character.then_some(contents),
                );
            }
            Some("C++") | Some("C++ Header") => {
                return count_c_like(
                    path,
                    language_name,
                    contents.as_bytes(),
                    no_complexity,
                    CStyleComplexity::Cpp,
                    compute_character.then_some(contents),
                );
            }
            Some("Dart" | "Java" | "JavaScript" | "TypeScript" | "TypeScript Typings") => {
                return count_c_syntax_like(
                    path,
                    language_name,
                    language.expect("matched C-syntax language"),
                    contents.as_bytes(),
                    no_complexity,
                    compute_character.then_some(contents),
                );
            }
            Some("HTML" | "SVG" | "XHTML" | "XML") => {
                return count_markup_like(
                    path,
                    language_name,
                    language.expect("matched markup language"),
                    contents.as_bytes(),
                    no_complexity,
                    compute_character.then_some(contents),
                );
            }
            Some("TCL") => {
                return count_tcl_text(
                    path,
                    language_name,
                    language.expect("matched TCL language"),
                    contents,
                    no_complexity,
                    compute_character.then_some(contents),
                );
            }
            _ => {}
        }
        if language.is_some_and(can_count_as_plain_text) {
            return count_plain_text(
                path,
                language_name,
                contents.as_bytes(),
                compute_character.then_some(contents),
            );
        }
        if let Some(language) = language.filter(|language| can_count_line_comment_only(language)) {
            return count_line_comment_only(
                path,
                language_name,
                language,
                contents.as_bytes(),
                compute_character.then_some(contents),
            );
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

pub fn count_bytes_fast(
    path: String,
    language_name: String,
    language: Option<&'static Language>,
    bytes: &[u8],
    no_complexity: bool,
) -> Option<FileStats> {
    match language {
        Some(language) if can_count_as_plain_text(language) => {
            return Some(count_plain_text(path, language_name, bytes, None));
        }
        Some(language) if can_count_line_comment_only(language) => {
            return Some(count_line_comment_only(
                path,
                language_name,
                language,
                bytes,
                None,
            ));
        }
        _ => {}
    }
    match language.map(|language| language.name) {
        Some("Go") => Some(count_go(path, language_name, bytes, no_complexity, None)),
        Some("Python") => Some(count_python(
            path,
            language_name,
            bytes,
            no_complexity,
            None,
        )),
        Some("C") => Some(count_c_like(
            path,
            language_name,
            bytes,
            no_complexity,
            CStyleComplexity::C {
                include_case: false,
            },
            None,
        )),
        Some("C Header") => Some(count_c_like(
            path,
            language_name,
            bytes,
            no_complexity,
            CStyleComplexity::C { include_case: true },
            None,
        )),
        Some("C++") | Some("C++ Header") => Some(count_c_like(
            path,
            language_name,
            bytes,
            no_complexity,
            CStyleComplexity::Cpp,
            None,
        )),
        Some("Dart" | "Java" | "JavaScript" | "TypeScript" | "TypeScript Typings") => {
            Some(count_c_syntax_like(
                path,
                language_name,
                language.expect("matched C-syntax language"),
                bytes,
                no_complexity,
                None,
            ))
        }
        Some("HTML" | "SVG" | "XHTML" | "XML") => Some(count_markup_like(
            path,
            language_name,
            language.expect("matched markup language"),
            bytes,
            no_complexity,
            None,
        )),
        _ => None,
    }
}

fn count_markup_like(
    path: String,
    language: String,
    syntax: &Language,
    bytes: &[u8],
    no_complexity: bool,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut in_block = false;
    let mut in_quote = false;
    let mut escaped = false;
    let mut line_complexity = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            finish_counted_line(
                &mut stats,
                line_code || in_quote,
                line_comment || in_block,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            line_code = in_quote;
            line_comment = in_block;
            line_complexity = 0;
            escaped = false;
            continue;
        }

        if in_block {
            line_comment = true;
            if starts_with_bytes(bytes, i, b"-->") {
                in_block = false;
                i += 3;
            } else {
                i += 1;
            }
            continue;
        }

        if in_quote {
            line_code = true;
            if escaped {
                escaped = false;
                i += 1;
            } else if bytes[i] == b'\\' {
                escaped = true;
                i += 1;
            } else if bytes[i] == b'"' {
                in_quote = false;
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }

        match bytes[i] {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            b'<' if starts_with_bytes(bytes, i, b"<!--") => {
                line_comment = true;
                in_block = true;
                i += 4;
                continue;
            }
            b'"' if c_syntax_quote_enabled(syntax, b'"') && !is_escaped_c_quote_start(bytes, i) => {
                line_code = true;
                in_quote = true;
                escaped = false;
                i += 1;
                continue;
            }
            _ => {}
        }

        line_code = true;
        if !no_complexity && c_syntax_complexity_candidate(syntax, bytes[i]) {
            let prefix_boundary = i == 0
                || bytes
                    .get(i - 1)
                    .is_some_and(|byte| is_original_whitespace_byte(*byte));
            if prefix_boundary
                && go_trie_style_match_at_with_limit(
                    bytes,
                    i,
                    bytes.len(),
                    syntax.complexity_checks,
                )
            {
                line_complexity += 1;
            }
            if go_trie_style_match_at_with_limit(
                bytes,
                i,
                bytes.len(),
                syntax.complexity_checks_postfix,
            ) && !go_trie_style_match_at_with_limit(
                bytes,
                i,
                bytes.len(),
                syntax.complexity_checks_postfix_excludes,
            ) {
                line_complexity += 1;
            }
        }
        i += 1;
    }

    if line_start < bytes.len() {
        finish_counted_line(
            &mut stats,
            line_code || in_quote,
            line_comment || in_block,
            line_complexity,
            no_complexity,
        );
    }
    stats
}

fn count_c_syntax_like(
    path: String,
    language: String,
    syntax: &Language,
    bytes: &[u8],
    no_complexity: bool,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut in_block = false;
    let mut quote = None::<u8>;
    let mut escaped = false;
    let mut line_complexity = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            finish_counted_line(
                &mut stats,
                line_code || quote.is_some(),
                line_comment || in_block,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            line_code = quote.is_some();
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
            } else {
                i += 1;
            }
            continue;
        }

        if let Some(end_quote) = quote {
            line_code = true;
            if escaped {
                escaped = false;
                i += 1;
            } else if bytes[i] == b'\\' {
                escaped = true;
                i += 1;
            } else if bytes[i] == end_quote {
                quote = None;
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }

        match bytes[i] {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"/*") => {
                line_comment = true;
                in_block = true;
                i += 2;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"//") => {
                line_comment = true;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'"' | b'\'' | b'`'
                if c_syntax_quote_enabled(syntax, bytes[i])
                    && !is_escaped_c_quote_start(bytes, i) =>
            {
                line_code = true;
                quote = Some(bytes[i]);
                escaped = false;
                i += 1;
                continue;
            }
            _ => {}
        }

        line_code = true;
        if !no_complexity && c_syntax_complexity_candidate(syntax, bytes[i]) {
            let prefix_boundary = i == 0
                || bytes
                    .get(i - 1)
                    .is_some_and(|byte| is_original_whitespace_byte(*byte));
            if prefix_boundary
                && go_trie_style_match_at_with_limit(
                    bytes,
                    i,
                    bytes.len(),
                    syntax.complexity_checks,
                )
            {
                line_complexity += 1;
            }
            if go_trie_style_match_at_with_limit(
                bytes,
                i,
                bytes.len(),
                syntax.complexity_checks_postfix,
            ) && !go_trie_style_match_at_with_limit(
                bytes,
                i,
                bytes.len(),
                syntax.complexity_checks_postfix_excludes,
            ) {
                line_complexity += 1;
            }
        }
        i += 1;
    }

    if line_start < bytes.len() {
        finish_counted_line(
            &mut stats,
            line_code || quote.is_some(),
            line_comment || in_block,
            line_complexity,
            no_complexity,
        );
    }
    stats
}

fn c_syntax_quote_enabled(syntax: &Language, quote: u8) -> bool {
    syntax
        .quotes
        .iter()
        .any(|candidate| candidate.start.as_bytes() == [quote].as_slice())
}

fn c_syntax_complexity_candidate(syntax: &Language, byte: u8) -> bool {
    match syntax.name {
        "Dart" | "SVG" => matches!(
            byte,
            b's' | b'w' | b'e' | b'f' | b'i' | b'|' | b'&' | b'!' | b'='
        ),
        "Java" => matches!(
            byte,
            b'f' | b's' | b'w' | b'c' | b'e' | b't' | b'i' | b'|' | b'&' | b'!' | b'='
        ),
        "JavaScript" => matches!(
            byte,
            b's' | b'w' | b'e' | b'f' | b'?' | b'i' | b'|' | b'&' | b'!' | b'='
        ),
        "TypeScript" | "TypeScript Typings" => matches!(
            byte,
            b's' | b'w' | b'e' | b'c' | b'f' | b'!' | b'=' | b'i' | b'|' | b'&' | b'?'
        ),
        _ => syntax
            .complexity_checks
            .iter()
            .chain(syntax.complexity_checks_postfix.iter())
            .any(|needle| needle.as_bytes().first() == Some(&byte)),
    }
}

fn count_c_like(
    path: String,
    language: String,
    bytes: &[u8],
    no_complexity: bool,
    complexity_style: CStyleComplexity,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut in_block = false;
    let mut in_string = false;
    let mut in_char = false;
    let mut escaped = false;
    let mut line_complexity = 0usize;
    let mut at_complexity_segment_start = true;
    let mut i = 0usize;

    while i < bytes.len() {
        if !in_block && !in_string && !in_char && i == line_start {
            if let Some(next_i) =
                try_count_c_like_plain_line(&mut stats, bytes, i, no_complexity, complexity_style)
            {
                i = next_i;
                line_start = i;
                line_code = false;
                line_comment = false;
                line_complexity = 0;
                at_complexity_segment_start = true;
                escaped = false;
                continue;
            }
        }

        if bytes[i] == b'\n' {
            finish_counted_line(
                &mut stats,
                line_code || in_string,
                line_comment || in_block,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            line_code = in_string;
            line_comment = in_block;
            line_complexity = 0;
            at_complexity_segment_start = true;
            escaped = false;
            continue;
        }

        if in_block {
            line_comment = true;
            if starts_with_bytes(bytes, i, b"*/") {
                in_block = false;
                i += 2;
                at_complexity_segment_start = true;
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
                at_complexity_segment_start = true;
            } else {
                i += 1;
            }
            continue;
        }

        if in_char {
            line_code = true;
            if escaped {
                escaped = false;
                i += 1;
            } else if bytes[i] == b'\\' {
                escaped = true;
                i += 1;
            } else if bytes[i] == b'\'' {
                in_char = false;
                i += 1;
                at_complexity_segment_start = true;
            } else {
                i += 1;
            }
            continue;
        }

        match bytes[i] {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"/*") => {
                line_comment = true;
                in_block = true;
                i += 2;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"//") => {
                line_comment = true;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'"' if !is_escaped_c_quote_start(bytes, i) => {
                line_code = true;
                in_string = true;
                escaped = false;
                i += 1;
                continue;
            }
            b'\'' => {
                line_code = true;
                in_char = true;
                escaped = false;
                i += 1;
                continue;
            }
            _ => {}
        }
        line_code = true;
        if !no_complexity && is_c_style_complexity_candidate(bytes[i], complexity_style) {
            let prefix_boundary =
                at_complexity_segment_start || i == 0 || bytes[i - 1].is_ascii_whitespace();
            if c_style_complexity_matches_with_boundary(bytes, i, complexity_style, prefix_boundary)
            {
                line_complexity += 1;
            }
        }
        at_complexity_segment_start = false;
        i += 1;
    }

    if line_start < bytes.len() {
        finish_counted_line(
            &mut stats,
            line_code || in_string,
            line_comment || in_block,
            line_complexity,
            no_complexity,
        );
    }
    stats
}

fn try_count_c_like_plain_line(
    stats: &mut FileStats,
    bytes: &[u8],
    start: usize,
    no_complexity: bool,
    complexity_style: CStyleComplexity,
) -> Option<usize> {
    let mut end = start;
    while end < bytes.len() && bytes[end] != b'\n' {
        if matches!(bytes[end], b'/' | b'"' | b'\'') {
            return None;
        }
        end += 1;
    }

    let line = &bytes[start..end];
    stats.lines += 1;
    if line.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r')) {
        stats.blanks += 1;
    } else {
        stats.code += 1;
        if !no_complexity {
            stats.complexity += c_style_complexity_count(line, complexity_style);
        }
    }

    Some(if end < bytes.len() { end + 1 } else { end })
}

fn c_style_complexity_count(bytes: &[u8], style: CStyleComplexity) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if is_c_style_complexity_candidate(bytes[i], style) {
            let prefix_boundary = i == 0
                || bytes
                    .get(i - 1)
                    .is_some_and(|byte| byte.is_ascii_whitespace());
            if c_style_complexity_matches_with_boundary(bytes, i, style, prefix_boundary) {
                count += 1;
            }
        }
        i += 1;
    }
    count
}

fn count_go(
    path: String,
    language: String,
    bytes: &[u8],
    no_complexity: bool,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut in_block = false;
    let mut in_string = false;
    let mut in_raw_string = false;
    let mut escaped = false;
    let mut line_complexity = 0usize;
    let mut at_complexity_segment_start = true;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            finish_counted_line(
                &mut stats,
                line_code || in_string || in_raw_string,
                line_comment || in_block,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            line_code = in_string || in_raw_string;
            line_comment = in_block;
            line_complexity = 0;
            at_complexity_segment_start = true;
            escaped = false;
            continue;
        }

        if in_block {
            line_comment = true;
            if starts_with_bytes(bytes, i, b"*/") {
                in_block = false;
                i += 2;
                at_complexity_segment_start = true;
            } else {
                i += 1;
            }
            continue;
        }

        if in_raw_string {
            line_code = true;
            if bytes[i] == b'`' {
                in_raw_string = false;
                i += 1;
                at_complexity_segment_start = true;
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
                at_complexity_segment_start = true;
            } else {
                i += 1;
            }
            continue;
        }

        match bytes[i] {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"/*") => {
                line_comment = true;
                in_block = true;
                i += 2;
                continue;
            }
            b'/' if starts_with_bytes(bytes, i, b"//") => {
                line_comment = true;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'"' => {
                line_code = true;
                in_string = true;
                escaped = false;
                i += 1;
                continue;
            }
            b'`' => {
                line_code = true;
                in_raw_string = true;
                i += 1;
                continue;
            }
            _ => {}
        }
        line_code = true;
        if !no_complexity && is_go_complexity_candidate(bytes[i]) {
            let prefix_boundary =
                at_complexity_segment_start || i == 0 || is_original_whitespace_byte(bytes[i - 1]);
            if go_complexity_matches_with_boundary(bytes, i, prefix_boundary) {
                line_complexity += 1;
            }
        }
        at_complexity_segment_start = false;
        i += 1;
    }

    if line_start < bytes.len() {
        finish_counted_line(
            &mut stats,
            line_code || in_string || in_raw_string,
            line_comment || in_block,
            line_complexity,
            no_complexity,
        );
    }
    stats
}

#[derive(Debug, Clone, Copy)]
struct PythonQuote {
    start: &'static [u8],
    end: &'static [u8],
    ignore_escape: bool,
    doc_string: bool,
}

#[derive(Debug, Clone, Copy)]
struct ActivePythonQuote {
    end: &'static [u8],
    ignore_escape: bool,
    as_comment: bool,
}

const PYTHON_QUOTES: &[PythonQuote] = &[
    PythonQuote {
        start: b"r\"\"\"",
        end: b"\"\"\"",
        ignore_escape: true,
        doc_string: true,
    },
    PythonQuote {
        start: b"r'''",
        end: b"'''",
        ignore_escape: true,
        doc_string: true,
    },
    PythonQuote {
        start: b"f\"\"\"",
        end: b"\"\"\"",
        ignore_escape: false,
        doc_string: true,
    },
    PythonQuote {
        start: b"f'''",
        end: b"'''",
        ignore_escape: false,
        doc_string: true,
    },
    PythonQuote {
        start: b"\"\"\"",
        end: b"\"\"\"",
        ignore_escape: false,
        doc_string: true,
    },
    PythonQuote {
        start: b"'''",
        end: b"'''",
        ignore_escape: false,
        doc_string: true,
    },
    PythonQuote {
        start: b"r'",
        end: b"'",
        ignore_escape: true,
        doc_string: false,
    },
    PythonQuote {
        start: b"r\"",
        end: b"\"",
        ignore_escape: true,
        doc_string: false,
    },
    PythonQuote {
        start: b"\"",
        end: b"\"",
        ignore_escape: false,
        doc_string: false,
    },
    PythonQuote {
        start: b"'",
        end: b"'",
        ignore_escape: false,
        doc_string: false,
    },
];

const PY_RAW_TRIPLE_DOUBLE_QUOTE: usize = 0;
const PY_RAW_TRIPLE_SINGLE_QUOTE: usize = 1;
const PY_F_TRIPLE_DOUBLE_QUOTE: usize = 2;
const PY_F_TRIPLE_SINGLE_QUOTE: usize = 3;
const PY_TRIPLE_DOUBLE_QUOTE: usize = 4;
const PY_TRIPLE_SINGLE_QUOTE: usize = 5;
const PY_RAW_SINGLE_QUOTE: usize = 6;
const PY_RAW_DOUBLE_QUOTE: usize = 7;
const PY_DOUBLE_QUOTE: usize = 8;
const PY_SINGLE_QUOTE: usize = 9;

fn count_python(
    path: String,
    language: String,
    bytes: &[u8],
    no_complexity: bool,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    let mut line_code = false;
    let mut line_comment = false;
    let mut active_quote = None::<ActivePythonQuote>;
    let mut line_complexity = 0usize;
    let mut at_complexity_segment_start = true;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            finish_counted_line(
                &mut stats,
                line_code,
                line_comment,
                line_complexity,
                no_complexity,
            );
            i += 1;
            line_start = i;
            line_code = active_quote.is_some_and(|quote| !quote.as_comment);
            line_comment = active_quote.is_some_and(|quote| quote.as_comment);
            line_complexity = 0;
            at_complexity_segment_start = true;
            continue;
        }

        if let Some(quote) = active_quote {
            if quote.as_comment {
                line_comment = true;
            } else {
                line_code = true;
            }
            if starts_with_bytes(bytes, i, quote.end)
                && (quote.ignore_escape || !is_escaped_python_quote(bytes, i))
            {
                active_quote = None;
                i += quote.end.len();
                at_complexity_segment_start = true;
            } else {
                i += 1;
            }
            continue;
        }

        if is_c_horizontal_space(bytes[i]) {
            i += 1;
            continue;
        }
        if bytes[i] == b'#' {
            line_comment = true;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if is_python_quote_start_candidate(bytes[i]) {
            if let Some(quote) = starts_with_python_quote(bytes, i) {
                let as_comment =
                    quote.doc_string && !line_code && is_blank_bytes(&bytes[line_start..i]);
                if as_comment {
                    line_comment = true;
                } else {
                    line_code = true;
                }
                active_quote = Some(ActivePythonQuote {
                    end: quote.end,
                    ignore_escape: quote.ignore_escape,
                    as_comment,
                });
                i += quote.start.len();
                continue;
            }
        }

        line_code = true;
        if !no_complexity && is_python_complexity_candidate(bytes[i]) {
            let prefix_boundary =
                at_complexity_segment_start || i == 0 || is_original_whitespace_byte(bytes[i - 1]);
            if python_complexity_matches_with_boundary(bytes, i, prefix_boundary) {
                line_complexity += 1;
            }
        }
        at_complexity_segment_start = false;
        i += 1;
    }

    if line_start < bytes.len() {
        finish_counted_line(
            &mut stats,
            line_code,
            line_comment,
            line_complexity,
            no_complexity,
        );
    }
    stats
}

fn is_python_quote_start_candidate(byte: u8) -> bool {
    matches!(byte, b'\'' | b'"' | b'r' | b'f')
}

fn count_plain_text(
    path: String,
    language: String,
    bytes: &[u8],
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_blank = true;
    for &byte in bytes {
        if byte == b'\n' {
            finish_plain_text_line_blank(&mut stats, line_blank);
            line_blank = true;
        } else if !matches!(byte, b' ' | b'\t' | b'\r') {
            line_blank = false;
        }
    }
    if bytes.last() != Some(&b'\n') {
        finish_plain_text_line_blank(&mut stats, line_blank);
    }
    stats
}

fn count_line_comment_only(
    path: String,
    language: String,
    syntax: &Language,
    bytes: &[u8],
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: bytes.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }
    if bytes.is_empty() {
        return stats;
    }

    let mut line_start = 0usize;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' {
            finish_line_comment_only_line(&mut stats, &bytes[line_start..index], syntax);
            line_start = index + 1;
        }
    }
    if bytes.last() != Some(&b'\n') {
        finish_line_comment_only_line(&mut stats, &bytes[line_start..], syntax);
    }
    stats
}

fn count_tcl_text(
    path: String,
    language: String,
    syntax: &'static Language,
    contents: &str,
    no_complexity: bool,
    character_contents: Option<&str>,
) -> FileStats {
    let mut stats = FileStats {
        path,
        language,
        bytes: contents.len(),
        ..FileStats::default()
    };
    if let Some(contents) = character_contents {
        record_character_lengths(&mut stats, contents);
    }

    let mut state = ScanState::default();
    for line in contents.lines() {
        let scan = if state.block.is_none()
            && state.quote.is_none()
            && !contains_tcl_quote_marker(line.as_bytes())
        {
            scan_tcl_line_without_quotes(line.as_bytes(), !no_complexity)
        } else {
            scan_line(line, syntax, &mut state, !no_complexity)
        };
        finish_counted_line(
            &mut stats,
            scan.code,
            scan.comment,
            scan.complexity,
            no_complexity,
        );
    }
    stats
}

fn finish_line_comment_only_line(stats: &mut FileStats, line: &[u8], syntax: &Language) {
    let Some(first) = line
        .iter()
        .position(|byte| !matches!(byte, b' ' | b'\t' | b'\r'))
    else {
        stats.lines += 1;
        stats.blanks += 1;
        return;
    };
    stats.lines += 1;
    if starts_with_line_comment(line, first, syntax) {
        stats.comments += 1;
    } else {
        stats.code += 1;
    }
}

fn starts_with_line_comment(line: &[u8], offset: usize, syntax: &Language) -> bool {
    syntax
        .line_comments
        .iter()
        .filter(|comment| !comment.is_empty())
        .any(|comment| line[offset..].starts_with(comment.as_bytes()))
}

fn tcl_complexity(bytes: &[u8]) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let prefix_boundary = i == 0 || is_original_whitespace_byte(bytes[i - 1]);
        if tcl_complexity_matches_with_boundary(bytes, i, prefix_boundary) {
            count += 1;
        }
        i += 1;
    }
    count
}

fn scan_tcl_line_without_quotes(bytes: &[u8], compute_complexity: bool) -> LineScan {
    let Some(first) = bytes
        .iter()
        .position(|byte| !matches!(byte, b' ' | b'\t' | b'\r'))
    else {
        return LineScan::default();
    };
    if bytes[first] == b'#' {
        return LineScan {
            code: false,
            comment: true,
            complexity: 0,
        };
    }
    let comment_start = bytes[first..]
        .iter()
        .position(|byte| *byte == b'#')
        .map(|offset| first + offset)
        .unwrap_or(bytes.len());
    LineScan {
        code: true,
        comment: false,
        complexity: if compute_complexity {
            tcl_complexity(&bytes[first..comment_start])
        } else {
            0
        },
    }
}

fn contains_tcl_quote_marker(bytes: &[u8]) -> bool {
    bytes.iter().enumerate().any(|(index, byte)| {
        *byte == b'\'' || (*byte == b'\\' && bytes.get(index + 1) == Some(&b'"'))
    })
}

fn tcl_complexity_matches_with_boundary(
    bytes: &[u8],
    offset: usize,
    prefix_boundary: bool,
) -> bool {
    match bytes[offset] {
        b's' if prefix_boundary => starts_with_bytes(bytes, offset, b"switch "),
        b'w' if prefix_boundary => starts_with_bytes(bytes, offset, b"while "),
        b'e' if prefix_boundary => starts_with_bytes(bytes, offset, b"else "),
        b'f' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"for ") || starts_with_bytes(bytes, offset, b"for(")
        }
        b'i' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"if ") || starts_with_bytes(bytes, offset, b"if(")
        }
        b'|' if prefix_boundary => starts_with_bytes(bytes, offset, b"|| "),
        b'&' if prefix_boundary => starts_with_bytes(bytes, offset, b"&& "),
        b'!' if prefix_boundary => starts_with_bytes(bytes, offset, b"!= "),
        b'=' if prefix_boundary => starts_with_bytes(bytes, offset, b"== "),
        _ => false,
    }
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

fn finish_counted_line(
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

fn finish_plain_text_line_blank(stats: &mut FileStats, blank: bool) {
    stats.lines += 1;
    if blank {
        stats.blanks += 1;
    } else {
        stats.code += 1;
    }
}

fn can_count_as_plain_text(language: &Language) -> bool {
    language.line_comments.is_empty()
        && language.multi_line.is_empty()
        && language.quotes.is_empty()
        && language.complexity_checks.is_empty()
        && language.complexity_checks_postfix.is_empty()
        && language.complexity_checks_postfix_excludes.is_empty()
}

fn can_count_line_comment_only(language: &Language) -> bool {
    language
        .line_comments
        .iter()
        .any(|comment| !comment.is_empty())
        && language.multi_line.is_empty()
        && language.quotes.is_empty()
        && language.complexity_checks.is_empty()
        && language.complexity_checks_postfix.is_empty()
        && language.complexity_checks_postfix_excludes.is_empty()
}

fn is_blank_bytes(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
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
                if language.name == "TCL" {
                    tcl_complexity(line.as_bytes())
                } else {
                    complexity(line, language)
                }
            } else {
                0
            },
        };
    }

    if language.name == "TCL"
        && state.block.is_none()
        && state.quote.is_none()
        && !contains_tcl_quote_marker(line.as_bytes())
    {
        return scan_tcl_line_without_quotes(line.as_bytes(), compute_complexity);
    }

    let mut scan = LineScan::default();
    let mut code_segment_start = None::<usize>;
    let mut i = 0usize;
    while i < line.len() {
        if let Some(block) = state.block.clone() {
            scan.comment = true;
            if language.nested_multiline && line[i..].starts_with(block.start) {
                state.block = Some(BlockState {
                    depth: block.depth + 1,
                    ..block.clone()
                });
                i += block.start.len();
            } else if line[i..].starts_with(block.end.as_str()) {
                let next_depth = block.depth.saturating_sub(1);
                state.block = (next_depth > 0).then_some(BlockState {
                    depth: next_depth,
                    ..block.clone()
                });
                i += block.end.as_str().len();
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
                end: BlockEnd::Static(end),
                depth: 1,
            });
            continue;
        }

        if let Some((start_len, end)) = cmake_bracket_comment(rest, language) {
            add_complexity_segment(
                line,
                &mut scan,
                language,
                compute_complexity,
                code_segment_start.take(),
                i,
            );
            scan.comment = true;
            i += start_len;
            state.block = Some(BlockState {
                start: "#[",
                end: BlockEnd::Dynamic(end),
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
        scan.complexity += complexity_in_range(line, language, start, end);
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

fn cmake_bracket_comment(text: &str, language: &Language) -> Option<(usize, String)> {
    if language.name != "CMake" || !text.starts_with("#[") {
        return None;
    }
    let bytes = text.as_bytes();
    let mut index = 2;
    while index < bytes.len() && bytes[index] == b'=' {
        index += 1;
    }
    if index >= bytes.len() || bytes[index] != b'[' {
        return None;
    }
    let equals = index - 2;
    let mut end = String::with_capacity(equals + 2);
    end.push(']');
    for _ in 0..equals {
        end.push('=');
    }
    end.push(']');
    Some((index + 1, end))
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
    matches!(quote.start.as_bytes().first(), Some(b'"' | b'\'' | b'`'))
        || matches!(
            quote.start.as_bytes(),
            [b'\\', b'"', ..] | [b'\\', b'\'', ..] | [b'\\', b'`', ..]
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

    complexity_in_range(line, language, 0, line.len())
}

fn complexity_in_range(line: &str, language: &Language, start: usize, end: usize) -> usize {
    if start >= end {
        return 0;
    }
    match language.name {
        "C" => return c_family_complexity(&line.as_bytes()[start..end], false),
        "C Header" => return c_family_complexity(&line.as_bytes()[start..end], true),
        _ => {}
    }

    let base = count_prefix_boundary_matches_once_per_offset_in_range(
        line,
        language.complexity_checks,
        start,
        end,
    );
    let postfix = count_postfix_matches_once_per_offset_in_range(
        line,
        language.complexity_checks_postfix,
        language.complexity_checks_postfix_excludes,
        start,
        end,
    );
    base + postfix
}

fn c_family_complexity(bytes: &[u8], include_case: bool) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if c_family_complexity_matches(bytes, i, include_case) {
            count += 1;
        }
        i += 1;
    }
    count
}

fn c_family_complexity_matches(bytes: &[u8], offset: usize, include_case: bool) -> bool {
    let prefix_boundary = offset == 0 || bytes[offset - 1].is_ascii_whitespace();
    c_family_complexity_matches_with_boundary(bytes, offset, include_case, prefix_boundary)
}

fn c_family_complexity_matches_with_boundary(
    bytes: &[u8],
    offset: usize,
    include_case: bool,
    prefix_boundary: bool,
) -> bool {
    match bytes[offset] {
        b's' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"switch ")
                || starts_with_bytes(bytes, offset, b"switch(")
        }
        b'w' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"while ")
                || starts_with_bytes(bytes, offset, b"while(")
        }
        b'c' if prefix_boundary && include_case => starts_with_bytes(bytes, offset, b"case "),
        b'e' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"else ") || starts_with_bytes(bytes, offset, b"else{")
        }
        b'f' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"for ") || starts_with_bytes(bytes, offset, b"for(")
        }
        b'i' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"if ") || starts_with_bytes(bytes, offset, b"if(")
        }
        b'|' if prefix_boundary => starts_with_bytes(bytes, offset, b"|| "),
        b'&' if prefix_boundary => starts_with_bytes(bytes, offset, b"&& "),
        b'!' if prefix_boundary => starts_with_bytes(bytes, offset, b"!= "),
        b'=' if prefix_boundary => starts_with_bytes(bytes, offset, b"== "),
        _ => false,
    }
}

fn c_style_complexity_matches_with_boundary(
    bytes: &[u8],
    offset: usize,
    style: CStyleComplexity,
    prefix_boundary: bool,
) -> bool {
    match style {
        CStyleComplexity::C { include_case } => {
            c_family_complexity_matches_with_boundary(bytes, offset, include_case, prefix_boundary)
        }
        CStyleComplexity::Cpp => {
            cpp_complexity_matches_with_boundary(bytes, offset, prefix_boundary)
        }
    }
}

fn is_c_family_complexity_candidate(byte: u8, include_case: bool) -> bool {
    matches!(
        byte,
        b's' | b'w' | b'e' | b'f' | b'i' | b'|' | b'&' | b'!' | b'='
    ) || (include_case && byte == b'c')
}

fn is_c_style_complexity_candidate(byte: u8, style: CStyleComplexity) -> bool {
    match style {
        CStyleComplexity::C { include_case } => {
            is_c_family_complexity_candidate(byte, include_case)
        }
        CStyleComplexity::Cpp => is_cpp_complexity_candidate(byte),
    }
}

fn cpp_complexity_matches_with_boundary(
    bytes: &[u8],
    offset: usize,
    prefix_boundary: bool,
) -> bool {
    match bytes[offset] {
        b's' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"switch ")
                || starts_with_bytes(bytes, offset, b"switch(")
        }
        b'w' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"while ")
                || starts_with_bytes(bytes, offset, b"while(")
        }
        b'c' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"catch ")
                || starts_with_bytes(bytes, offset, b"catch(")
        }
        b'e' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"else ") || starts_with_bytes(bytes, offset, b"else{")
        }
        b'f' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"for ") || starts_with_bytes(bytes, offset, b"for(")
        }
        b't' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"try ") || starts_with_bytes(bytes, offset, b"try{")
        }
        b'i' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"if ") || starts_with_bytes(bytes, offset, b"if(")
        }
        b'|' if prefix_boundary => starts_with_bytes(bytes, offset, b"|| "),
        b'&' if prefix_boundary => starts_with_bytes(bytes, offset, b"&& "),
        b'!' if prefix_boundary => starts_with_bytes(bytes, offset, b"!= "),
        b'=' if prefix_boundary => starts_with_bytes(bytes, offset, b"== "),
        _ => false,
    }
}

fn is_cpp_complexity_candidate(byte: u8) -> bool {
    matches!(
        byte,
        b's' | b'w' | b'c' | b'e' | b'f' | b't' | b'i' | b'|' | b'&' | b'!' | b'='
    )
}

fn go_complexity_matches_with_boundary(bytes: &[u8], offset: usize, prefix_boundary: bool) -> bool {
    match bytes[offset] {
        b's' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"switch ")
                || starts_with_bytes(bytes, offset, b"switch(")
                || starts_with_bytes(bytes, offset, b"switch{")
                || starts_with_bytes(bytes, offset, b"select ")
                || starts_with_bytes(bytes, offset, b"select{")
        }
        b'e' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"else ") || starts_with_bytes(bytes, offset, b"else{")
        }
        b'f' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"for ")
                || starts_with_bytes(bytes, offset, b"for(")
                || starts_with_bytes(bytes, offset, b"for{")
        }
        b'g' if prefix_boundary => starts_with_bytes(bytes, offset, b"go "),
        b'i' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"if ") || starts_with_bytes(bytes, offset, b"if(")
        }
        b'|' if prefix_boundary => starts_with_bytes(bytes, offset, b"|| "),
        b'&' if prefix_boundary => starts_with_bytes(bytes, offset, b"&& "),
        b'!' if prefix_boundary => starts_with_bytes(bytes, offset, b"!= "),
        b'=' if prefix_boundary => starts_with_bytes(bytes, offset, b"== "),
        _ => false,
    }
}

fn is_go_complexity_candidate(byte: u8) -> bool {
    matches!(
        byte,
        b's' | b'e' | b'f' | b'g' | b'i' | b'|' | b'&' | b'!' | b'='
    )
}

fn python_complexity_matches_with_boundary(
    bytes: &[u8],
    offset: usize,
    prefix_boundary: bool,
) -> bool {
    match bytes[offset] {
        b'f' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"finally ")
                || starts_with_bytes(bytes, offset, b"finally:")
                || starts_with_bytes(bytes, offset, b"for ")
                || starts_with_bytes(bytes, offset, b"for(")
        }
        b'e' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"except ")
                || starts_with_bytes(bytes, offset, b"except:")
                || starts_with_bytes(bytes, offset, b"elif ")
                || starts_with_bytes(bytes, offset, b"elif(")
                || starts_with_bytes(bytes, offset, b"else ")
                || starts_with_bytes(bytes, offset, b"else:")
        }
        b'w' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"while ")
                || starts_with_bytes(bytes, offset, b"while(")
                || starts_with_bytes(bytes, offset, b"with (")
                || starts_with_bytes(bytes, offset, b"with ")
        }
        b'm' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"match ")
                || starts_with_bytes(bytes, offset, b"match(")
        }
        b't' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"try ") || starts_with_bytes(bytes, offset, b"try:")
        }
        b'a' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"and ") || starts_with_bytes(bytes, offset, b"and(")
        }
        b'i' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"if ") || starts_with_bytes(bytes, offset, b"if(")
        }
        b'o' if prefix_boundary => {
            starts_with_bytes(bytes, offset, b"or ") || starts_with_bytes(bytes, offset, b"or(")
        }
        _ => false,
    }
}

fn is_python_complexity_candidate(byte: u8) -> bool {
    matches!(byte, b'f' | b'e' | b'w' | b'm' | b't' | b'a' | b'i' | b'o')
}

fn starts_with_python_quote(bytes: &[u8], offset: usize) -> Option<PythonQuote> {
    match bytes[offset] {
        b'r' => python_quote_match(bytes, offset, PY_RAW_TRIPLE_DOUBLE_QUOTE)
            .or_else(|| python_quote_match(bytes, offset, PY_RAW_TRIPLE_SINGLE_QUOTE))
            .or_else(|| python_quote_match(bytes, offset, PY_RAW_SINGLE_QUOTE))
            .or_else(|| python_quote_match(bytes, offset, PY_RAW_DOUBLE_QUOTE)),
        b'f' => python_quote_match(bytes, offset, PY_F_TRIPLE_DOUBLE_QUOTE)
            .or_else(|| python_quote_match(bytes, offset, PY_F_TRIPLE_SINGLE_QUOTE)),
        b'"' => python_quote_match(bytes, offset, PY_TRIPLE_DOUBLE_QUOTE)
            .or_else(|| python_quote_match(bytes, offset, PY_DOUBLE_QUOTE)),
        b'\'' => python_quote_match(bytes, offset, PY_TRIPLE_SINGLE_QUOTE)
            .or_else(|| python_quote_match(bytes, offset, PY_SINGLE_QUOTE)),
        _ => None,
    }
}

fn python_quote_match(bytes: &[u8], offset: usize, quote_index: usize) -> Option<PythonQuote> {
    let quote = PYTHON_QUOTES[quote_index];
    (starts_with_bytes(bytes, offset, quote.start)
        && !is_escaped_python_quote_start(bytes, offset, quote))
    .then_some(quote)
}

fn is_escaped_python_quote(bytes: &[u8], offset: usize) -> bool {
    if offset == 0 {
        return false;
    }
    let mut slashes = 0usize;
    let mut cursor = offset;
    while cursor > 0 && bytes[cursor - 1] == b'\\' {
        slashes += 1;
        cursor -= 1;
    }
    slashes % 2 == 1
}

fn is_escaped_python_quote_start(bytes: &[u8], offset: usize, quote: PythonQuote) -> bool {
    offset > 0 && bytes[offset - 1] == b'\\' && matches!(quote.start.first(), Some(b'"' | b'\''))
}

fn starts_with_bytes(haystack: &[u8], offset: usize, needle: &[u8]) -> bool {
    haystack.len() >= offset + needle.len() && &haystack[offset..offset + needle.len()] == needle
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

fn count_prefix_boundary_matches_once_per_offset_in_range(
    text: &str,
    needles: &[&str],
    start: usize,
    end: usize,
) -> usize {
    if needles.is_empty() {
        return 0;
    }
    let bytes = text.as_bytes();
    let mut count = 0usize;
    for index in start..end {
        if (index == 0
            || bytes
                .get(index - 1)
                .is_some_and(|byte| is_original_whitespace_byte(*byte)))
            && go_trie_style_match_at_with_limit(bytes, index, end, needles)
        {
            count += 1;
        }
    }
    count
}

fn count_postfix_matches_once_per_offset_in_range(
    text: &str,
    needles: &[&str],
    excludes: &[&str],
    start: usize,
    end: usize,
) -> usize {
    if needles.is_empty() {
        return 0;
    }
    let bytes = text.as_bytes();
    let mut count = 0usize;
    for index in start..end {
        if go_trie_style_match_at_with_limit(bytes, index, end, needles)
            && !go_trie_style_match_at_with_limit(bytes, index, end, excludes)
        {
            count += 1;
        }
    }
    count
}

fn go_trie_style_match_at_with_limit(
    text: &[u8],
    offset: usize,
    limit: usize,
    needles: &[&str],
) -> bool {
    let Some(&first) = text.get(offset) else {
        return false;
    };
    let mut max_depth = 0usize;
    let mut terminal_at_max_depth = false;
    for needle in needles {
        let needle = needle.as_bytes();
        if needle.first() != Some(&first) {
            continue;
        }

        let max = needle.len().min(limit.saturating_sub(offset));
        let mut depth = 0usize;
        while depth < max && text[offset + depth] == needle[depth] {
            depth += 1;
        }

        if depth > max_depth {
            max_depth = depth;
            terminal_at_max_depth = depth == needle.len();
        } else if depth == max_depth && depth == needle.len() {
            terminal_at_max_depth = true;
        }
    }

    max_depth > 0 && terminal_at_max_depth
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
    fn python_docstring_closer_with_comment_suffix_stays_comment() {
        let lang = language::language_by_name("Python").unwrap();
        let stats = count_text(
            "doc.py".to_string(),
            "Python".to_string(),
            Some(lang),
            "\"\"\"generated header\n\n\"\"\"#\"\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 0);
        assert_eq!(stats.comments, 3);
        assert_eq!(stats.blanks, 0);
    }

    #[test]
    fn python_empty_docstring_closes_immediately() {
        let lang = language::language_by_name("Python").unwrap();
        let stats = count_text(
            "doc.py".to_string(),
            "Python".to_string(),
            Some(lang),
            "def f():\n    \"\"\"\"\"\"\n\n    # comment\n    print(1)\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 5);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.comments, 2);
        assert_eq!(stats.blanks, 1);
    }

    #[test]
    fn python_empty_raw_string_closes_immediately() {
        let lang = language::language_by_name("Python").unwrap();
        let stats = count_text(
            "doc.py".to_string(),
            "Python".to_string(),
            Some(lang),
            "value = r''\n\n# after\n",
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
    fn go_empty_raw_string_closes_immediately() {
        let lang = language::language_by_name("Go").unwrap();
        let stats = count_text(
            "x.go".to_string(),
            "Go".to_string(),
            Some(lang),
            "package main\nfunc f() {\n\tx := ``, 1\n\t// counted as code by original\n\n\tif true {}\n}\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 7);
        assert_eq!(stats.code, 5);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 1);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn cmake_equal_delimited_bracket_comment_is_comment() {
        let lang = language::language_by_name("CMake").unwrap();
        let stats = count_text(
            "FindThing.cmake".to_string(),
            "CMake".to_string(),
            Some(lang),
            "#[==[.rst:\nFindThing\n#]==]\nfind_library(THING thing)\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 4);
        assert_eq!(stats.code, 1);
        assert_eq!(stats.comments, 3);
        assert_eq!(stats.blanks, 0);
    }

    #[test]
    fn fortran_bang_equals_line_is_comment() {
        let lang = language::language_by_name("Fortran Modern").unwrap();
        let stats = count_text(
            "x.F90".to_string(),
            "Fortran Modern".to_string(),
            Some(lang),
            "!=======================================================================\nprogram x\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 2);
        assert_eq!(stats.code, 1);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 0);
        assert_eq!(stats.complexity, 0);
    }

    #[test]
    fn csharp_interpolated_verbatim_quoted_quotes_do_not_leak_string_state() {
        let lang = language::language_by_name("C#").unwrap();
        let stats = count_text(
            "x.cs".to_string(),
            "C#".to_string(),
            Some(lang),
            "var s = $@\"\"\"{path}\"\"\";\n\n// after\n",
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
    fn cpp_fast_path_counts_cpp_specific_complexity_outside_comments_and_strings() {
        let lang = language::language_by_name("C++").unwrap();
        let stats = count_text(
            "x.cpp".to_string(),
            "C++".to_string(),
            Some(lang),
            "if(x) { puts(\"try{ if(\"); } else{\ntry{ run(); } catch(...) { a && b; }\n// switch(x)\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.complexity, 5);
    }

    #[test]
    fn cpp_character_literal_double_quote_does_not_leak_string_state() {
        let lang = language::language_by_name("C++").unwrap();
        let stats = count_text(
            "x.cpp".to_string(),
            "C++".to_string(),
            Some(lang),
            "char quote = '\"';\n\nif (x) {}\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.blanks, 1);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn python_fast_path_only_checks_quote_prefix_candidates() {
        let lang = language::language_by_name("Python").unwrap();
        let stats = count_text(
            "x.py".to_string(),
            "Python".to_string(),
            Some(lang),
            "def f(x):\n    s = f\"if {x}\"\n    r = r'for'\n    \"\"\"doc\n    if ignored\n    \"\"\"\n    if x and y:\n        return s\n# comment\n\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 10);
        assert_eq!(stats.code, 5);
        assert_eq!(stats.comments, 4);
        assert_eq!(stats.blanks, 1);
        assert_eq!(stats.complexity, 2);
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
    fn generic_complexity_keeps_original_prefix_boundary_after_string() {
        let lang = language::language_by_name("JavaScript").unwrap();
        let stats = count_text(
            "x.js".to_string(),
            "JavaScript".to_string(),
            Some(lang),
            "assert.sameValue(undefined, \"hello\"?.a);\n ?.b;\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 2);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.complexity, 1);
    }

    #[test]
    fn typescript_postfix_complexity_counts_overlapping_nullish_assignment_once() {
        let lang = language::language_by_name("TypeScript").unwrap();
        let stats = count_text(
            "x.ts".to_string(),
            "TypeScript".to_string(),
            Some(lang),
            "const x = a ??= b;\nconst y = a ?? b;\noldValue?.removeEventListener?.(name, listener);\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 3);
        assert_eq!(stats.complexity, 4);
    }

    #[test]
    fn escaped_backtick_does_not_start_template_string() {
        let lang = language::language_by_name("JavaScript").unwrap();
        let stats = count_text(
            "x.js".to_string(),
            "JavaScript".to_string(),
            Some(lang),
            "return /\\bstring\\b/.test(x) && !/^[\\'\\\"\\`]/.test(line)\n\nif (x) {}\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.code, 2);
        assert_eq!(stats.blanks, 1);
        assert_eq!(stats.complexity, 2);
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
    fn perl_form_feed_before_hash_still_starts_line_comment() {
        let lang = language::language_by_name("Perl").unwrap();
        let stats = count_text(
            "x.pl".to_string(),
            "Perl".to_string(),
            Some(lang),
            "\u{0c}# section\n",
            false,
            false,
            false,
        );
        assert_eq!(stats.lines, 1);
        assert_eq!(stats.code, 0);
        assert_eq!(stats.comments, 1);
        assert_eq!(stats.blanks, 0);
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
    fn c_else_before_brace_counts_as_complexity_like_original() {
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
        assert_eq!(stats.complexity, 2);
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
