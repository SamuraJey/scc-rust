use crate::cli::Options;
use crate::count::Stats;

pub fn render(stats: &[Stats], opts: &Options) -> Result<String, String> {
    if !opts.format_multi.is_empty() {
        return render_multi(stats, opts);
    }
    render_one(stats, &opts.format, opts.by_file)
}

fn render_multi(stats: &[Stats], opts: &Options) -> Result<String, String> {
    let mut stdout = String::new();
    for item in opts
        .format_multi
        .split(',')
        .filter(|s| !s.trim().is_empty())
    {
        let (fmt, dest) = item
            .split_once(':')
            .ok_or_else(|| format!("invalid format-multi entry: {item}"))?;
        let rendered = render_one(stats, fmt.trim(), opts.by_file)?;
        if dest.trim() == "stdout" {
            stdout.push_str(&rendered);
            if !rendered.ends_with('\n') {
                stdout.push('\n');
            }
        } else {
            std::fs::write(dest.trim(), rendered.as_bytes())
                .map_err(|e| format!("unable to be written to for format {fmt}: {e}"))?;
        }
    }
    Ok(stdout)
}

fn render_one(stats: &[Stats], format: &str, by_file: bool) -> Result<String, String> {
    match format.to_ascii_lowercase().as_str() {
        "" | "tabular" => Ok(render_tabular(stats, by_file)),
        "wide" => Ok(render_wide(stats, by_file)),
        "json" => serde_json::to_string_pretty(stats).map_err(|e| e.to_string()),
        "json2" => serde_json::to_string_pretty(stats).map_err(|e| e.to_string()),
        "csv" => Ok(render_csv(stats, by_file, false)),
        "csv-stream" => Ok(render_csv(stats, by_file, true)),
        "cloc-yaml" | "cloc-yml" => Ok(render_yaml(stats, by_file)),
        "html" => Ok(render_html(stats, by_file, true)),
        "html-table" => Ok(render_html(stats, by_file, false)),
        "sql" => Ok(render_sql(stats, by_file, true)),
        "sql-insert" => Ok(render_sql(stats, by_file, false)),
        "openmetrics" => Ok(render_openmetrics(stats, by_file)),
        other => Err(format!("unknown format: {other}")),
    }
}

fn render_tabular(stats: &[Stats], by_file: bool) -> String {
    let mut out = String::new();
    out.push_str("Language,Files,Lines,Code,Comments,Blanks,Complexity,Bytes\n");
    for stat in stats {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            stat.name,
            stat.files,
            stat.lines,
            stat.code,
            stat.comment,
            stat.blank,
            stat.complexity,
            stat.bytes
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!(
                        "{},{},{},{},{},{},{},{}\n",
                        file.language,
                        1,
                        file.lines,
                        file.code,
                        file.comment,
                        file.blank,
                        file.complexity,
                        file.bytes
                    ));
                }
            }
        }
    }
    out
}

fn render_wide(stats: &[Stats], by_file: bool) -> String {
    let mut out = String::new();
    out.push_str("Language,Files,Lines,Blanks,Comments,Code,Complexity,Complexity/Lines\n");
    for stat in stats {
        let ratio = if stat.lines == 0 {
            0.0
        } else {
            stat.complexity as f64 / stat.lines as f64
        };
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{:.2}\n",
            stat.name,
            stat.files,
            stat.lines,
            stat.blank,
            stat.comment,
            stat.code,
            stat.complexity,
            ratio
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    let ratio = if file.lines == 0 {
                        0.0
                    } else {
                        file.complexity as f64 / file.lines as f64
                    };
                    out.push_str(&format!(
                        "{},{},{},{},{},{},{},{:.2}\n",
                        file.language,
                        1,
                        file.lines,
                        file.blank,
                        file.comment,
                        file.code,
                        file.complexity,
                        ratio
                    ));
                }
            }
        }
    }
    out
}

fn render_csv(stats: &[Stats], by_file: bool, stream: bool) -> String {
    let mut out = String::new();
    let header = if stream {
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,Uloc\n"
    } else {
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC\n"
    };
    out.push_str(header);
    for stat in stats {
        out.push_str(&format!(
            "{},,{}, {},{},{},{},{},{},0\n",
            stat.name,
            stat.name,
            stat.lines,
            stat.code,
            stat.comment,
            stat.blank,
            stat.complexity,
            stat.bytes
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!(
                        "{},,{}, {},{},{},{},{},{},0\n",
                        file.language,
                        file.name,
                        file.lines,
                        file.code,
                        file.comment,
                        file.blank,
                        file.complexity,
                        file.bytes
                    ));
                }
            }
        }
    }
    out
}

fn render_yaml(stats: &[Stats], by_file: bool) -> String {
    let mut out = String::from("header:\n  cloc: scc\n");
    out.push_str(&format!(
        "SUM:\n  files: {}\n",
        stats.iter().map(|s| s.files).sum::<u64>()
    ));
    for stat in stats {
        out.push_str(&format!(
            "{}:\n  n_files: {}\n  n_lines: {}\n",
            stat.name, stat.files, stat.lines
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!("  - {}\n", file.name));
                }
            }
        }
    }
    out
}

fn render_html(stats: &[Stats], by_file: bool, wrap: bool) -> String {
    let mut out = String::new();
    if wrap {
        out.push_str("<html lang=\"en\"><head><meta charset=\"utf-8\" /><title>scc html output</title></head><body>");
    }
    out.push_str("<table id=\"scc-table\">");
    out.push_str("<tr><th>Language</th><th>Files</th><th>Lines</th><th>Comments</th><th>Blanks</th><th>Code</th><th>Complexity</th><th>Bytes</th></tr>");
    for stat in stats {
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            stat.name, stat.files, stat.lines, stat.comment, stat.blank, stat.code, stat.complexity, stat.bytes
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!(
                        "<tr><td>{}</td><td>1</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                        file.language, file.lines, file.comment, file.blank, file.code, file.complexity, file.bytes
                    ));
                }
            }
        }
    }
    out.push_str("</table>");
    if wrap {
        out.push_str("</body></html>\n");
    }
    out
}

fn render_sql(stats: &[Stats], by_file: bool, include_schema: bool) -> String {
    let mut out = String::new();
    if include_schema {
        out.push_str("create table metadata (   -- github.com/boyter/scc\n");
        out.push_str("insert into metadata values('scc');\n");
    } else {
        out.push_str("begin transaction;\n");
    }
    for stat in stats {
        out.push_str(&format!(
            "insert into t values('{}',{},{});\n",
            stat.name, stat.lines, stat.code
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!(
                        "insert into t values('{}',{},{});\n",
                        file.language, file.lines, file.code
                    ));
                }
            }
        }
    }
    if !include_schema {
        out.push_str("commit;\n");
    }
    out
}

fn render_openmetrics(stats: &[Stats], by_file: bool) -> String {
    let mut out = String::from("# TYPE scc_lines gauge\n# HELP scc_lines Number of lines.\n");
    for stat in stats {
        out.push_str(&format!(
            "scc_lines{{language=\"{}\"}} {}\n",
            stat.name, stat.lines
        ));
        if by_file {
            if let Some(files) = &stat.file_rows {
                for file in files {
                    out.push_str(&format!(
                        "scc_lines{{language=\"{}\",file=\"{}\"}} {}\n",
                        file.language, file.name, file.lines
                    ));
                }
            }
        }
    }
    out.push_str("# EOF\n");
    out
}
