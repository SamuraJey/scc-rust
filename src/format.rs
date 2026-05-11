use crate::cli::Options;
use crate::count::Stats;
use std::fs;

pub fn emit(rows: &[Stats], opts: &Options) -> Result<(), String> {
    if !opts.format_multi.is_empty() {
        for target in opts.format_multi.split(',') {
            let Some((fmt, dest)) = target.split_once(':') else {
                continue;
            };
            let body = render(rows, fmt, opts)?;
            if dest == "stdout" {
                print!("{body}");
            } else {
                fs::write(dest, body).map_err(|e| e.to_string())?;
            }
        }
        return Ok(());
    }
    let body = render(rows, &opts.format, opts)?;
    if opts.output.is_empty() {
        print!("{body}");
    } else {
        fs::write(&opts.output, body).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn render(rows: &[Stats], fmt: &str, opts: &Options) -> Result<String, String> {
    match fmt.to_ascii_lowercase().as_str() {
        "tabular" => Ok(tabular(rows, opts, false)),
        "wide" => Ok(tabular(rows, opts, true)),
        "json" | "json2" => serde_json::to_string_pretty(rows)
            .map(|s| s + "\n")
            .map_err(|e| e.to_string()),
        "csv" | "csv-stream" => Ok(csv(rows, opts)),
        "cloc-yaml" | "cloc-yml" => Ok(yaml(rows)),
        "html" | "html-table" => Ok(html(rows)),
        "sql" | "sql-insert" => Ok(sql(rows)),
        "openmetrics" => Ok(openmetrics(rows)),
        other => Err(format!("unrecognized output format: {other}")),
    }
}

fn totals(rows: &[Stats]) -> Stats {
    let mut t = Stats {
        name: "Total".into(),
        ..Default::default()
    };
    for r in rows {
        t.files += r.files;
        t.lines += r.lines;
        t.blank += r.blank;
        t.comment += r.comment;
        t.code += r.code;
        t.complexity += r.complexity;
        t.bytes += r.bytes;
    }
    t
}
fn tabular(rows: &[Stats], opts: &Options, wide: bool) -> String {
    let mut s = String::new();
    let ascii = opts.ci;
    let sep = if ascii {
        "--------------------------------------------------------------------------------\n"
    } else {
        "────────────────────────────────────────────────────────────────────────────────\n"
    };
    s.push_str(sep);
    s.push_str(&format!(
        "{:<20} {:>8} {:>8} {:>8} {:>9} {:>8} {:>10}\n",
        "Language",
        "Files",
        "Lines",
        "Blanks",
        "Comments",
        "Code",
        if opts.no_complexity {
            "Bytes"
        } else {
            "Complexity"
        }
    ));
    s.push_str(sep);
    for r in rows {
        push_row(&mut s, r, opts);
        if opts.by_file {
            if let Some(files) = &r.file_rows {
                for f in files {
                    s.push_str(&format!(
                        "  {:<18} {:>8} {:>8} {:>8} {:>9} {:>8} {:>10}\n",
                        trim(&f.name, 18),
                        1,
                        f.lines,
                        f.blank,
                        f.comment,
                        f.code,
                        if opts.no_complexity {
                            f.bytes
                        } else {
                            f.complexity
                        }
                    ));
                }
            }
        }
    }
    s.push_str(sep);
    let t = totals(rows);
    push_row(&mut s, &t, opts);
    s.push_str(sep);
    if wide || opts.wide {
        s.push_str(&format!(
            "Processed {} bytes, {:.3} megabytes (SI)\n",
            t.bytes,
            t.bytes as f64 / 1_000_000.0
        ));
    }
    s
}
fn push_row(s: &mut String, r: &Stats, opts: &Options) {
    s.push_str(&format!(
        "{:<20} {:>8} {:>8} {:>8} {:>9} {:>8} {:>10}\n",
        trim(&r.name, 20),
        r.files,
        r.lines,
        r.blank,
        r.comment,
        r.code,
        if opts.no_complexity {
            r.bytes
        } else {
            r.complexity
        }
    ));
}
fn trim(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n.saturating_sub(1)).collect::<String>() + "…"
    }
}
fn csv(rows: &[Stats], opts: &Options) -> String {
    let mut s = "Language,Files,Lines,Blanks,Comments,Code,Complexity,Bytes\n".to_string();
    for r in rows {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            r.name,
            r.files,
            r.lines,
            r.blank,
            r.comment,
            r.code,
            if opts.no_complexity { 0 } else { r.complexity },
            r.bytes
        ));
    }
    s
}
fn yaml(rows: &[Stats]) -> String {
    let mut s = String::new();
    for r in rows {
        s.push_str(&format!(
            "{}:\n  files: {}\n  lines: {}\n  blanks: {}\n  comments: {}\n  code: {}\n",
            r.name, r.files, r.lines, r.blank, r.comment, r.code
        ));
    }
    s
}
fn html(rows: &[Stats]) -> String {
    let mut s =
        "<table><tr><th>Language</th><th>Files</th><th>Lines</th><th>Code</th></tr>".to_string();
    for r in rows {
        s.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            r.name, r.files, r.lines, r.code
        ));
    }
    s + "</table>\n"
}
fn sql(rows: &[Stats]) -> String {
    let mut s = "CREATE TABLE IF NOT EXISTS scc(language TEXT, files INTEGER, lines INTEGER, code INTEGER);\n".to_string();
    for r in rows {
        s.push_str(&format!(
            "INSERT INTO scc VALUES('{}',{},{},{});\n",
            r.name.replace('\'', "''"),
            r.files,
            r.lines,
            r.code
        ));
    }
    s
}
fn openmetrics(rows: &[Stats]) -> String {
    let mut s = String::new();
    for r in rows {
        let label = r.name.replace('"', "");
        s.push_str(&format!("scc_files{{language=\"{}\"}} {}\nscc_lines{{language=\"{}\"}} {}\nscc_code{{language=\"{}\"}} {}\n", label,r.files,label,r.lines,label,r.code));
    }
    s
}
