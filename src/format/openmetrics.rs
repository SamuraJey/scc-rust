use crate::model::FileStats;

use super::model::{display_language, sorted_files, totals};
use super::text::esc;

pub(super) fn render_openmetrics(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s = String::from(
        "# TYPE scc_files gauge\n# HELP scc_files Number of sourcecode files.\n# TYPE scc_lines gauge\n# HELP scc_lines Number of lines.\n# TYPE scc_code gauge\n# HELP scc_code Number of lines of actual code.\n# TYPE scc_comments gauge\n# HELP scc_comments Number of comments.\n# TYPE scc_blanks gauge\n# HELP scc_blanks Number of blank lines.\n# TYPE scc_complexity gauge\n# HELP scc_complexity Code complexity.\n# TYPE scc_bytes gauge\n# UNIT scc_bytes bytes\n# HELP scc_bytes Size in bytes.\n",
    );
    if by_file {
        for f in sorted_files(files, sort_by) {
            let lang = esc(&display_language(f));
            let path = esc(&f.path);
            s.push_str(&format!(
                "scc_lines{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.lines
            ));
            s.push_str(&format!(
                "scc_code{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.code
            ));
            s.push_str(&format!(
                "scc_comments{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.comments
            ));
            s.push_str(&format!(
                "scc_blanks{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.blanks
            ));
            s.push_str(&format!(
                "scc_complexity{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.complexity
            ));
            s.push_str(&format!(
                "scc_bytes{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.bytes
            ));
        }
        s.push_str("# EOF");
        return s;
    }
    for t in totals(files, sort_by) {
        let language = esc(&t.language);
        s.push_str(&format!(
            "scc_files{{language=\"{language}\"}} {}\n",
            t.files
        ));
        s.push_str(&format!(
            "scc_lines{{language=\"{language}\"}} {}\n",
            t.lines
        ));
        s.push_str(&format!("scc_code{{language=\"{language}\"}} {}\n", t.code));
        s.push_str(&format!(
            "scc_comments{{language=\"{language}\"}} {}\n",
            t.comments
        ));
        s.push_str(&format!(
            "scc_blanks{{language=\"{language}\"}} {}\n",
            t.blanks
        ));
        s.push_str(&format!(
            "scc_complexity{{language=\"{language}\"}} {}\n",
            t.complexity
        ));
        s.push_str(&format!(
            "scc_bytes{{language=\"{language}\"}} {}\n",
            t.bytes
        ));
    }
    s
}
