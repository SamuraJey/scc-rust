use crate::model::FileStats;

use super::localization::yaml_float;
use super::model::{grand_total, totals};

pub(super) fn render_yaml(files: &[FileStats], elapsed_seconds: f64) -> String {
    let totals = totals(files, "name");
    let grand = grand_total(&totals);
    let files_per_second = grand.files as f64 / elapsed_seconds;
    let lines_per_second = grand.lines as f64 / elapsed_seconds;
    let mut s = format!(
        "# scc-rust\nheader:\n  url: scc-rust\n  version: {}\n  elapsed_seconds: {}\n  n_files: {}\n  n_lines: {}\n  files_per_second: {}\n  lines_per_second: {}\n",
        env!("CARGO_PKG_VERSION"),
        yaml_float(elapsed_seconds),
        grand.files,
        grand.lines,
        yaml_float(files_per_second),
        yaml_float(lines_per_second)
    );
    for t in &totals {
        s.push_str(&format!(
            "{}:\n  name: {}\n  code: {}\n  comment: {}\n  blank: {}\n  nFiles: {}\n",
            t.language, t.language, t.code, t.comments, t.blanks, t.files
        ));
    }
    s.push_str(&format!(
        "SUM:\n  code: {}\n  comment: {}\n  blank: {}\n  nFiles: {}\n",
        grand.code, grand.comments, grand.blanks, grand.files
    ));
    s
}
