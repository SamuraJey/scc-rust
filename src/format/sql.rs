use crate::model::FileSummary;
pub fn render(files: &[FileSummary]) -> String {
    let mut out = String::from("create table t(language text, code integer);\n");
    for f in files {
        out.push_str(&format!(
            "insert into t values('{}',{});\n",
            f.language.replace('\'', "''"),
            f.code
        ));
    }
    out
}
