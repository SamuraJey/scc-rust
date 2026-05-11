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

pub fn render(
    files: &[FileStats],
    format: &str,
    by_file: bool,
    sort_by: &str,
    character: bool,
) -> Result<String, String> {
    match format {
        "tabular" | "wide" => Ok(render_tabular(files, by_file, sort_by, character)),
        "json" | "json2" => Ok(render_json(files, by_file, sort_by)),
        "csv" | "csv-stream" => Ok(render_csv(files, by_file, sort_by)),
        "cloc-yaml" | "cloc-yml" => Ok(render_yaml(files, sort_by)),
        "html" | "html-table" => Ok(render_html(files, by_file, sort_by)),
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

fn render_tabular(files: &[FileStats], by_file: bool, sort_by: &str, character: bool) -> String {
    let mut s = String::from(
        "Language                 Files     Lines   Blanks  Comments     Code Complexity\n",
    );
    if by_file {
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}  {}\n",
                f.language, 1, f.lines, f.blanks, f.comments, f.code, f.complexity, f.path
            ));
            if character {
                s.push_str(&format!(
                    "MaxLine / MeanLine {:>6} {:>11}\n",
                    f.max_line_length,
                    mean_line_length_file(f)
                ));
            }
        }
    } else {
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
                t.language, t.files, t.lines, t.blanks, t.comments, t.code, t.complexity
            ));
            if character {
                s.push_str(&format!(
                    "MaxLine / MeanLine {:>6} {:>11}\n",
                    t.max_line_length,
                    mean_line_length_total(&t)
                ));
            }
        }
    }
    s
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

fn render_csv(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s = String::new();
    if by_file {
        s.push_str("Language,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC,Generated,Minified\n");
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                csv(&f.language),
                csv(&f.path),
                f.lines,
                f.code,
                f.comments,
                f.blanks,
                f.complexity,
                f.bytes,
                f.uloc,
                f.generated,
                f.minified
            ));
        }
    } else {
        s.push_str(
            "Language,Lines,Code,Comments,Blanks,Complexity,Bytes,Files,ULOC,Generated,Minified\n",
        );
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                csv(&t.language),
                t.lines,
                t.code,
                t.comments,
                t.blanks,
                t.complexity,
                t.bytes,
                t.files,
                t.uloc,
                t.generated,
                t.minified
            ));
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
