use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let mut out = String::from("<!doctype html><table><tr><th>Language</th><th>Code</th></tr>");
    for f in files {
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>",
            f.language, f.code
        ));
    }
    out.push_str("</table>\n");
    out
}
