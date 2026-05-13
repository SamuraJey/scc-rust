use crate::model::FileStats;

use super::model::{display_language, grand_total, sorted_files, totals, Total};
use super::tabular::{push_cocomo, push_locomo};
use super::text::esc;
use super::RenderOptions;

pub(super) fn render_html(
    files: &[FileStats],
    by_file: bool,
    sort_by: &str,
    table_only: bool,
    options: &RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let mut s = String::new();
    if !table_only {
        s.push_str("<html lang=\"en\"><head><meta charset=\"utf-8\" /><title>scc html output</title><style>table { border-collapse: collapse; }td, th { border: 1px solid #999; padding: 0.5rem; text-align: left;}</style></head><body>");
    }
    s.push_str("<table id=\"scc-table\">\n\t<thead><tr>\n\t\t<th>Language</th>\n\t\t<th>Files</th>\n\t\t<th>Lines</th>\n\t\t<th>Blank</th>\n\t\t<th>Comment</th>\n\t\t<th>Code</th>\n\t\t<th>Complexity</th>\n\t\t<th>Bytes</th>\n\t\t<th>Uloc</th>\n\t</tr></thead>\n\t<tbody>");
    let sorted_files = by_file.then(|| sorted_files(files, sort_by));
    for t in &totals {
        push_html_summary_row(&mut s, t, "th");
        if by_file {
            let Some(sorted_files) = &sorted_files else {
                continue;
            };
            for f in sorted_files
                .iter()
                .copied()
                .filter(|file| display_language(file) == t.language)
            {
                push_html_file_row(&mut s, f);
            }
        }
    }
    s.push_str("</tbody>\n\t<tfoot>");
    let mut total = grand;
    total.language = "Total".to_string();
    push_html_summary_row(&mut s, &total, "th");
    let mut has_cost_output = false;
    if !options.no_cocomo {
        let mut cocomo = String::new();
        push_cocomo(&mut cocomo, total.code, options);
        s.push_str(&format!(
            "\n\t<tr>\n\t\t<th colspan=\"9\">{}</th>\n\t</tr>",
            cocomo.replace('\n', "<br>")
        ));
        has_cost_output = true;
    }
    if options.locomo {
        let mut locomo = String::new();
        push_locomo(&mut locomo, total.code, total.complexity, options);
        s.push_str(&format!(
            "\n\t<tr>\n\t\t<th colspan=\"9\">{}</th>\n\t</tr>",
            locomo.replace('\n', "<br>")
        ));
        has_cost_output = true;
    }
    if has_cost_output {
        s.push_str("</tfoot>\n\t</table>");
    } else {
        s.push_str("</tfoot></table>");
    }
    if !table_only {
        s.push_str("</body></html>\n");
    }
    s
}

fn push_html_summary_row(s: &mut String, t: &Total, cell: &str) {
    s.push_str(&format!(
        "<tr>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t</tr>",
        esc(&t.language),
        t.files,
        t.lines,
        t.blanks,
        t.comments,
        t.code,
        t.complexity,
        t.bytes,
        t.uloc
    ));
}

fn push_html_file_row(s: &mut String, f: &FileStats) {
    s.push_str(&format!(
        "<tr>\n\t\t<td>{}</td>\n\t\t<td></td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t</tr>",
        esc(&f.path),
        f.lines,
        f.blanks,
        f.comments,
        f.code,
        f.complexity,
        f.bytes,
        f.uloc
    ));
}
