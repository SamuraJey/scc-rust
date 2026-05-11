use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let mut out = String::from("---\nheader:\n  generated_by: scc-rust stage-one skeleton\nSUM:\n");
    for f in files {
        out.push_str(&format!(
            "  - language: {}\n    code: {}\n",
            f.language, f.code
        ));
    }
    out
}
