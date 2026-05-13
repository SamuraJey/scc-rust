use std::collections::BTreeMap;

use crate::model::FileStats;

#[derive(Debug, Clone, Default)]
pub(super) struct Total {
    pub(super) language: String,
    pub(super) files: usize,
    pub(super) lines: usize,
    pub(super) blanks: usize,
    pub(super) comments: usize,
    pub(super) code: usize,
    pub(super) complexity: usize,
    pub(super) weighted_complexity: f64,
    pub(super) bytes: usize,
    pub(super) uloc: usize,
    pub(super) max_line_length: usize,
    pub(super) line_length_sum: usize,
    pub(super) line_length_count: usize,
    pub(super) generated: usize,
    pub(super) minified: usize,
}

pub(super) fn totals(files: &[FileStats], sort_by: &str) -> Vec<Total> {
    let mut map: BTreeMap<String, Total> = BTreeMap::new();
    for f in files {
        let language = display_language(f);
        let t = map.entry(language.clone()).or_insert_with(|| Total {
            language,
            ..Total::default()
        });
        t.files += 1;
        t.lines += f.lines;
        t.blanks += f.blanks;
        t.comments += f.comments;
        t.code += f.code;
        t.complexity += f.complexity;
        t.weighted_complexity += complexity_weight(f.complexity, f.code);
        t.bytes += f.bytes;
        t.uloc += f.uloc;
        t.max_line_length = t.max_line_length.max(f.max_line_length);
        t.line_length_sum += f.line_length_sum;
        t.line_length_count += f.line_length_count;
        t.generated += usize::from(f.generated);
        t.minified += usize::from(f.minified);
    }
    let mut totals = map.into_values().collect::<Vec<_>>();
    sort_totals(&mut totals, sort_by);
    totals
}

pub(super) fn grand_total(totals: &[Total]) -> Total {
    totals.iter().fold(
        Total {
            language: "Total".to_string(),
            ..Total::default()
        },
        |mut acc, total| {
            acc.files += total.files;
            acc.lines += total.lines;
            acc.blanks += total.blanks;
            acc.comments += total.comments;
            acc.code += total.code;
            acc.complexity += total.complexity;
            acc.weighted_complexity += total.weighted_complexity;
            acc.bytes += total.bytes;
            acc.uloc += total.uloc;
            acc.max_line_length = acc.max_line_length.max(total.max_line_length);
            acc.line_length_sum += total.line_length_sum;
            acc.line_length_count += total.line_length_count;
            acc.generated += total.generated;
            acc.minified += total.minified;
            acc
        },
    )
}

pub(super) fn complexity_weight(complexity: usize, code: usize) -> f64 {
    if code == 0 {
        0.0
    } else {
        complexity as f64 / code as f64 * 100.0
    }
}

pub(super) fn percent(value: usize, total: usize) -> String {
    if total == 0 {
        "0.0%".to_string()
    } else {
        format!("{:.1}%", value as f64 * 100.0 / total as f64)
    }
}

pub(super) fn mean_line_length_file(file: &FileStats) -> usize {
    file.line_length_sum
        .checked_div(file.line_length_count)
        .unwrap_or(0)
}

pub(super) fn mean_line_length_total(total: &Total) -> usize {
    total
        .line_length_sum
        .checked_div(total.line_length_count)
        .unwrap_or(0)
}

pub(super) fn display_language(file: &FileStats) -> String {
    if file.generated {
        format!("{} (gen)", file.language)
    } else if file.minified {
        format!("{} (min)", file.language)
    } else {
        file.language.clone()
    }
}

pub(super) fn file_name(path: &str) -> &str {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

pub(super) fn sort_totals(totals: &mut [Total], sort_by: &str) {
    totals.sort_by(|a, b| {
        let tie = || a.language.cmp(&b.language);
        match sort_by {
            "name" | "names" | "language" | "languages" | "lang" | "langs" => tie(),
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(tie),
            "blank" | "blanks" => b.blanks.cmp(&a.blanks).then_with(tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(tie),
            "comment" | "comments" => b.comments.cmp(&a.comments).then_with(tie),
            "complexity" | "complexitys" | "comp" => b.complexity.cmp(&a.complexity).then_with(tie),
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(tie),
            "file" | "files" | "" => b.files.cmp(&a.files).then_with(tie),
            _ => b.files.cmp(&a.files).then_with(tie),
        }
    });
}

pub(super) fn sorted_files<'a>(files: &'a [FileStats], sort_by: &str) -> Vec<&'a FileStats> {
    let mut sorted = files.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| {
        let path_tie = || a.path.cmp(&b.path);
        match sort_by {
            "language" | "languages" | "lang" | "langs" => {
                a.language.cmp(&b.language).then_with(path_tie)
            }
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(path_tie),
            "blank" | "blanks" => b.blanks.cmp(&a.blanks).then_with(path_tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(path_tie),
            "comment" | "comments" => b.comments.cmp(&a.comments).then_with(path_tie),
            "complexity" | "complexitys" | "comp" => {
                b.complexity.cmp(&a.complexity).then_with(path_tie)
            }
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(path_tie),
            "name" | "names" | "" => a.path.cmp(&b.path),
            _ => a.path.cmp(&b.path),
        }
    });
    sorted
}

pub(super) fn file_extension(path: &str) -> String {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_string()
}

pub(super) fn file_dirname(path: &str) -> String {
    std::path::Path::new(path)
        .parent()
        .map(|parent| {
            let mut parent = parent.to_string_lossy().to_string();
            if !parent.ends_with('/') {
                parent.push('/');
            }
            parent
        })
        .unwrap_or_default()
}
