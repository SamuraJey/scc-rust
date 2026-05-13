use crate::model::FileStats;

use super::model::{display_language, file_name, sorted_files, totals};
use super::text::{csv, csv_always};

pub(super) fn render_csv(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s = String::new();
    if by_file {
        s.push_str("Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC\n");
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\n",
                csv(&display_language(f)),
                csv(&f.path),
                csv(file_name(&f.path)),
                f.lines,
                f.code,
                f.comments,
                f.blanks,
                f.complexity,
                f.bytes,
                f.uloc
            ));
        }
    } else {
        s.push_str("Language,Lines,Code,Comments,Blanks,Complexity,Bytes,Files,ULOC\n");
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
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
        }
    }
    s
}

pub(super) fn render_csv_stream(files: &[FileStats], sort_by: &str) -> String {
    let mut s = String::from(
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,Uloc\n",
    );
    for f in sorted_files(files, sort_by) {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            csv(&display_language(f)),
            csv_always(&f.path),
            csv_always(file_name(&f.path)),
            f.lines,
            f.code,
            f.comments,
            f.blanks,
            f.complexity,
            f.bytes,
            f.uloc
        ));
    }
    s
}
