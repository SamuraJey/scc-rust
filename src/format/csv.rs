use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let mut out = String::from("Language,Filename,Lines,Blank,Comment,Code,Complexity\n");
    for f in files {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            f.language, f.path, f.lines, f.blanks, f.comments, f.code, f.complexity
        ));
    }
    out
}
