use std::collections::BTreeMap;

use crate::model::FileStats;

pub const FORMATS: &[&str] = &[
    "tabular",
    "wide",
    "json",
    "json2",
    "csv",
    "csv-stream",
    "cloc-yaml",
    "cloc-yml",
    "html",
    "html-table",
    "sql",
    "sql-insert",
    "openmetrics",
];

#[derive(Debug, Clone, Default)]
struct Total {
    language: String,
    files: usize,
    lines: usize,
    blanks: usize,
    comments: usize,
    code: usize,
    complexity: usize,
    bytes: usize,
    uloc: usize,
    max_line_length: usize,
    line_length_sum: usize,
    line_length_count: usize,
    generated: usize,
    minified: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RenderOptions {
    pub by_file: bool,
    pub character: bool,
    pub percent: bool,
    pub no_cocomo: bool,
    pub no_size: bool,
    pub no_hborder: bool,
    pub ci: bool,
    pub show_generated_columns: bool,
}

pub fn render(
    files: &[FileStats],
    format: &str,
    sort_by: &str,
    options: RenderOptions,
) -> Result<String, String> {
    match format {
        "tabular" | "wide" => Ok(render_tabular(files, format == "wide", sort_by, options)),
        "json" | "json2" => Ok(render_json(files, options.by_file, sort_by)),
        "csv" | "csv-stream" => Ok(render_csv(files, options.by_file, sort_by, options)),
        "cloc-yaml" | "cloc-yml" => Ok(render_yaml(files, sort_by)),
        "html" | "html-table" => Ok(render_html(files, options.by_file, sort_by)),
        "sql" | "sql-insert" => Ok(render_sql(files, sort_by)),
        "openmetrics" => Ok(render_openmetrics(files, sort_by)),
        other => Err(format!("invalid format: {other}")),
    }
}

fn totals(files: &[FileStats], sort_by: &str) -> Vec<Total> {
    let mut map: BTreeMap<String, Total> = BTreeMap::new();
    for f in files {
        let t = map.entry(f.language.clone()).or_insert_with(|| Total {
            language: f.language.clone(),
            ..Total::default()
        });
        t.files += 1;
        t.lines += f.lines;
        t.blanks += f.blanks;
        t.comments += f.comments;
        t.code += f.code;
        t.complexity += f.complexity;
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

fn render_tabular(
    files: &[FileStats],
    wide: bool,
    sort_by: &str,
    options: RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let width = if wide { 109 } else { 79 };
    let mut s = String::with_capacity(files.len().saturating_mul(96) + totals.len() * 192 + 512);
    let sorted_by_file = options.by_file.then(|| sorted_files(files, sort_by));

    push_border(&mut s, width, options);
    if wide {
        s.push_str(
            "Language                              Files     Lines   Blanks  Comments     Code Complexity Complexity/Lines\n",
        );
    } else {
        s.push_str(
            "Language                 Files     Lines   Blanks  Comments     Code Complexity\n",
        );
    }
    push_border(&mut s, width, options);

    for t in &totals {
        push_total_row(&mut s, t, wide);
        if options.percent {
            push_percent_row(&mut s, t, &grand, wide);
        }
        if options.character {
            push_character_row(&mut s, t.max_line_length, mean_line_length_total(t));
        }
        if options.by_file {
            push_border(&mut s, width, options);
            let Some(sorted_files) = &sorted_by_file else {
                continue;
            };
            for f in sorted_files
                .iter()
                .copied()
                .filter(|file| file.language == t.language)
            {
                push_file_row(&mut s, f, wide);
                if options.character {
                    push_character_row(&mut s, f.max_line_length, mean_line_length_file(f));
                }
            }
        }
    }

    push_border(&mut s, width, options);
    let mut total = grand;
    total.language = "Total".to_string();
    push_total_row(&mut s, &total, wide);
    push_border(&mut s, width, options);
    if !options.no_cocomo {
        push_cocomo(&mut s, total.code);
    }
    if !options.no_size {
        push_size(&mut s, total.bytes);
    }
    push_border(&mut s, width, options);
    s
}

fn push_total_row(s: &mut String, total: &Total, wide: bool) {
    if wide {
        s.push_str(&format!(
            "{:<35} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16.2}\n",
            total.language,
            total.files,
            total.lines,
            total.blanks,
            total.comments,
            total.code,
            total.complexity,
            complexity_per_line(total.complexity, total.lines)
        ));
    } else {
        s.push_str(&format!(
            "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
            total.language,
            total.files,
            total.lines,
            total.blanks,
            total.comments,
            total.code,
            total.complexity
        ));
    }
}

fn push_file_row(s: &mut String, file: &FileStats, wide: bool) {
    if wide {
        s.push_str(&format!(
            "{:<35} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16.2}\n",
            file.path,
            1,
            file.lines,
            file.blanks,
            file.comments,
            file.code,
            file.complexity,
            complexity_per_line(file.complexity, file.lines)
        ));
    } else {
        s.push_str(&format!(
            "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
            file.path, 1, file.lines, file.blanks, file.comments, file.code, file.complexity
        ));
    }
}

fn push_percent_row(s: &mut String, total: &Total, grand: &Total, wide: bool) {
    if wide {
        s.push_str(&format!(
            "{:<35} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16}\n",
            "Percentage",
            percent(total.files, grand.files),
            percent(total.lines, grand.lines),
            percent(total.blanks, grand.blanks),
            percent(total.comments, grand.comments),
            percent(total.code, grand.code),
            percent(total.complexity, grand.complexity),
            percent_ratio(
                complexity_per_line(total.complexity, total.lines),
                complexity_per_line(grand.complexity, grand.lines)
            )
        ));
    } else {
        s.push_str(&format!(
            "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
            "Percentage",
            percent(total.files, grand.files),
            percent(total.lines, grand.lines),
            percent(total.blanks, grand.blanks),
            percent(total.comments, grand.comments),
            percent(total.code, grand.code),
            percent(total.complexity, grand.complexity)
        ));
    }
}

fn push_character_row(s: &mut String, max: usize, mean: usize) {
    s.push_str(&format!("MaxLine / MeanLine {:>6} {:>11}\n", max, mean));
}

fn push_border(s: &mut String, width: usize, options: RenderOptions) {
    if options.no_hborder {
        return;
    }
    let ch = if options.ci { '-' } else { '─' };
    s.extend(std::iter::repeat(ch).take(width));
    s.push('\n');
}

fn push_cocomo(s: &mut String, code: usize) {
    let cost = code.saturating_mul(20);
    let schedule = (code as f64).max(1.0).powf(0.33) / 4.0;
    let people = if schedule == 0.0 {
        0.0
    } else {
        code as f64 / 1_000.0 / schedule
    };
    s.push_str(&format!("Estimated Cost to Develop (organic) ${cost}\n"));
    s.push_str(&format!(
        "Estimated Schedule Effort (organic) {:.2} months\n",
        schedule
    ));
    s.push_str(&format!(
        "Estimated People Required (organic) {:.2}\n",
        people
    ));
}

fn push_size(s: &mut String, bytes: usize) {
    s.push_str(&format!(
        "Processed {bytes} bytes, {:.3} megabytes (SI)\n",
        bytes as f64 / 1_000_000.0
    ));
}

fn grand_total(totals: &[Total]) -> Total {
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

fn complexity_per_line(complexity: usize, lines: usize) -> f64 {
    if lines == 0 {
        0.0
    } else {
        complexity as f64 / lines as f64
    }
}

fn percent(value: usize, total: usize) -> String {
    if total == 0 {
        "0.0%".to_string()
    } else {
        format!("{:.1}%", value as f64 * 100.0 / total as f64)
    }
}

fn percent_ratio(value: f64, total: f64) -> String {
    if total == 0.0 {
        "0.0%".to_string()
    } else {
        format!("{:.1}%", value * 100.0 / total)
    }
}

fn mean_line_length_file(file: &FileStats) -> usize {
    file.line_length_sum
        .checked_div(file.line_length_count)
        .unwrap_or(0)
}

fn mean_line_length_total(total: &Total) -> usize {
    total
        .line_length_sum
        .checked_div(total.line_length_count)
        .unwrap_or(0)
}

fn render_csv(files: &[FileStats], by_file: bool, sort_by: &str, options: RenderOptions) -> String {
    let mut s = String::new();
    if by_file {
        s.push_str("Language,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC");
        if options.show_generated_columns {
            s.push_str(",Generated,Minified");
        }
        s.push('\n');
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}",
                csv(&f.language),
                csv(&f.path),
                f.lines,
                f.code,
                f.comments,
                f.blanks,
                f.complexity,
                f.bytes,
                f.uloc
            ));
            if options.show_generated_columns {
                s.push_str(&format!(",{},{}", f.generated, f.minified));
            }
            s.push('\n');
        }
    } else {
        s.push_str("Language,Lines,Code,Comments,Blanks,Complexity,Bytes,Files,ULOC");
        if options.show_generated_columns {
            s.push_str(",Generated,Minified");
        }
        s.push('\n');
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}",
                csv(&t.language),
                t.lines,
                t.code,
                t.comments,
                t.blanks,
                t.complexity,
                t.bytes,
                t.files,
                t.uloc
            ));
            if options.show_generated_columns {
                s.push_str(&format!(",{},{}", t.generated, t.minified));
            }
            s.push('\n');
        }
    }
    s
}

fn render_json(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    if by_file {
        let body = sorted_files(files, sort_by)
            .iter()
            .map(|file| json_file(file))
            .collect::<Vec<_>>()
            .join(",");
        format!("[{}]\n", body)
    } else {
        let body = totals(files, sort_by)
            .iter()
            .map(json_total)
            .collect::<Vec<_>>()
            .join(",");
        format!("[{}]\n", body)
    }
}

fn render_yaml(files: &[FileStats], sort_by: &str) -> String {
    let mut s = String::from("---\nheader:\n  generated_by: scc-rust stage-one\nSUM:\n");
    for t in totals(files, sort_by) {
        s.push_str(&format!(
            "  {}:\n    nFiles: {}\n    code: {}\n",
            t.language, t.files, t.code
        ));
    }
    s
}

fn render_html(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s =
        String::from("<!doctype html><table><tr><th>Language</th><th>Files</th><th>Code</th></tr>");
    if by_file {
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "<tr><td>{}</td><td>1</td><td>{}</td></tr>",
                esc(&f.language),
                f.code
            ));
        }
    } else {
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                esc(&t.language),
                t.files,
                t.code
            ));
        }
    }
    s.push_str("</table>\n");
    s
}

fn render_sql(files: &[FileStats], sort_by: &str) -> String {
    let mut s =
        String::from("CREATE TABLE metadata(language TEXT, files INTEGER, code INTEGER);\n");
    for t in totals(files, sort_by) {
        s.push_str(&format!(
            "INSERT INTO metadata(language, files, code) VALUES('{}', {}, {});\n",
            t.language.replace('\'', "''"),
            t.files,
            t.code
        ));
    }
    s
}

fn render_openmetrics(files: &[FileStats], sort_by: &str) -> String {
    let mut s = String::new();
    for t in totals(files, sort_by) {
        s.push_str(&format!(
            "scc_code_lines{{language=\"{}\"}} {}\n",
            esc(&t.language),
            t.code
        ));
    }
    s
}

fn sort_totals(totals: &mut [Total], sort_by: &str) {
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

fn sorted_files<'a>(files: &'a [FileStats], sort_by: &str) -> Vec<&'a FileStats> {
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

fn json_file(f: &FileStats) -> String {
    format!("{{\"Name\":\"{}\",\"Language\":\"{}\",\"Lines\":{},\"Blank\":{},\"Comment\":{},\"Code\":{},\"Complexity\":{},\"Bytes\":{},\"ULOC\":{}}}", esc(&f.path), esc(&f.language), f.lines, f.blanks, f.comments, f.code, f.complexity, f.bytes, f.uloc)
}
fn json_total(t: &Total) -> String {
    format!("{{\"Name\":\"{}\",\"Lines\":{},\"Blank\":{},\"Comment\":{},\"Code\":{},\"Complexity\":{},\"Bytes\":{},\"Count\":{},\"ULOC\":{}}}", esc(&t.language), t.lines, t.blanks, t.comments, t.code, t.complexity, t.bytes, t.files, t.uloc)
}
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
fn csv(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
