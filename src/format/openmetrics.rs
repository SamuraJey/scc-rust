use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let mut out = String::new();
    for f in files {
        out.push_str(&format!(
            "scc_code{{language=\"{}\"}} {}\n",
            f.language, f.code
        ));
    }
    out
}
