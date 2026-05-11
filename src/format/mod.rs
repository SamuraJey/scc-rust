use std::collections::BTreeMap;

use crate::model::FileStats;

pub fn print_tabular(files: &[FileStats]) {
    let mut totals: BTreeMap<&str, (usize, usize, usize, usize, usize)> = BTreeMap::new();
    for file in files {
        let entry = totals.entry(&file.language).or_insert((0, 0, 0, 0, 0));
        entry.0 += 1;
        entry.1 += file.lines;
        entry.2 += file.blanks;
        entry.3 += file.comments;
        entry.4 += file.code;
    }
    println!("Language                 Files     Lines     Blanks   Comments Code");
    println!("---------------------------------------------------------------");
    for (language, (files, lines, blanks, comments, code)) in totals {
        println!(
            "{:<24} {:>5} {:>9} {:>8} {:>8} {:>8}",
            language, files, lines, blanks, comments, code
        );
    }
}
