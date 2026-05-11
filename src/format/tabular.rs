use crate::model::FileSummary;
use std::collections::BTreeMap;

pub fn render(files: &[FileSummary], by_file: bool) -> String {
    let mut s = String::from("───────────────────────────────────────────────────────────────────────────────\nLanguage                 Files     Lines   Blanks  Comments     Code Complexity\n───────────────────────────────────────────────────────────────────────────────\n");
    if by_file {
        for f in files {
            row(&mut s, &f.path, 1, f);
        }
    } else {
        let mut map: BTreeMap<String, (usize, FileSummary)> = BTreeMap::new();
        for f in files {
            let e = map.entry(f.language.clone()).or_insert_with(|| {
                (
                    0,
                    FileSummary {
                        language: f.language.clone(),
                        ..Default::default()
                    },
                )
            });
            e.0 += 1;
            e.1.lines += f.lines;
            e.1.blanks += f.blanks;
            e.1.comments += f.comments;
            e.1.code += f.code;
            e.1.complexity += f.complexity;
        }
        for (name, (count, f)) in map {
            row(&mut s, &name, count, &f);
        }
    }
    s
}

fn row(s: &mut String, name: &str, files: usize, f: &FileSummary) {
    s.push_str(&format!(
        "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
        name, files, f.lines, f.blanks, f.comments, f.code, f.complexity
    ));
}
