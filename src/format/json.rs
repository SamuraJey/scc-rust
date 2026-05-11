use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let body = files.iter().map(|f| format!("{{\"Name\":\"{}\",\"Language\":\"{}\",\"Lines\":{},\"Blank\":{},\"Comment\":{},\"Code\":{},\"Complexity\":{}}}", esc(&f.path), esc(&f.language), f.lines, f.blanks, f.comments, f.code, f.complexity)).collect::<Vec<_>>().join(",");
    format!("[{}]\n", body)
}
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
