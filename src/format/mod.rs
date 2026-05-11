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
    generated: usize,
    minified: usize,
}

pub fn render(files: &[FileStats], format: &str, by_file: bool) -> Result<String, String> {
    match format {
        "tabular" | "wide" => Ok(render_tabular(files, by_file)),
        "json" | "json2" => Ok(render_json(files, by_file)),
        "csv" | "csv-stream" => Ok(render_csv(files, by_file)),
        "cloc-yaml" | "cloc-yml" => Ok(render_yaml(files)),
        "html" | "html-table" => Ok(render_html(files, by_file)),
        "sql" | "sql-insert" => Ok(render_sql(files)),
        "openmetrics" => Ok(render_openmetrics(files)),
        other => Err(format!("invalid format: {other}")),
    }
}

fn totals(files: &[FileStats]) -> Vec<Total> {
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
        t.generated += usize::from(f.generated);
        t.minified += usize::from(f.minified);
    }
    map.into_values().collect()
}

fn render_tabular(files: &[FileStats], by_file: bool) -> String {
    let mut s = String::from(
        "Language                 Files     Lines   Blanks  Comments     Code Complexity\n",
    );
    if by_file {
        for f in files {
            s.push_str(&format!(
                "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}  {}\n",
                f.language, 1, f.lines, f.blanks, f.comments, f.code, f.complexity, f.path
            ));
        }
    } else {
        for t in totals(files) {
            s.push_str(&format!(
                "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
                t.language, t.files, t.lines, t.blanks, t.comments, t.code, t.complexity
            ));
        }
    }
    s
}

fn render_csv(files: &[FileStats], by_file: bool) -> String {
    let mut s = String::new();
    if by_file {
        s.push_str("Language,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC,Generated,Minified\n");
        for f in files {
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
        for t in totals(files) {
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

fn render_json(files: &[FileStats], by_file: bool) -> String {
    if by_file {
        let body = files.iter().map(json_file).collect::<Vec<_>>().join(",");
        format!("[{}]\n", body)
    } else {
        let body = totals(files)
            .iter()
            .map(json_total)
            .collect::<Vec<_>>()
            .join(",");
        format!("[{}]\n", body)
    }
}

fn render_yaml(files: &[FileStats]) -> String {
    let mut s = String::from("---\nheader:\n  generated_by: scc-rust stage-one\nSUM:\n");
    for t in totals(files) {
        s.push_str(&format!(
            "  {}:\n    nFiles: {}\n    code: {}\n",
            t.language, t.files, t.code
        ));
    }
    s
}

fn render_html(files: &[FileStats], by_file: bool) -> String {
    let mut s =
        String::from("<!doctype html><table><tr><th>Language</th><th>Files</th><th>Code</th></tr>");
    if by_file {
        for f in files {
            s.push_str(&format!(
                "<tr><td>{}</td><td>1</td><td>{}</td></tr>",
                esc(&f.language),
                f.code
            ));
        }
    } else {
        for t in totals(files) {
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

fn render_sql(files: &[FileStats]) -> String {
    let mut s =
        String::from("CREATE TABLE metadata(language TEXT, files INTEGER, code INTEGER);\n");
    for t in totals(files) {
        s.push_str(&format!(
            "INSERT INTO metadata(language, files, code) VALUES('{}', {}, {});\n",
            t.language.replace('\'', "''"),
            t.files,
            t.code
        ));
    }
    s
}

fn render_openmetrics(files: &[FileStats]) -> String {
    let mut s = String::new();
    for t in totals(files) {
        s.push_str(&format!(
            "scc_code_lines{{language=\"{}\"}} {}\n",
            esc(&t.language),
            t.code
        ));
    }
    s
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
