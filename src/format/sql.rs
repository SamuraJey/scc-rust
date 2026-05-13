use crate::model::FileStats;

use super::estimates::{cocomo_estimates, locomo_estimate};
use super::model::{display_language, file_dirname, file_name, grand_total, sorted_files, totals};
use super::text::{sql_escape, sql_project};
use super::RenderOptions;

pub(super) fn render_sql(
    files: &[FileStats],
    sort_by: &str,
    include_schema: bool,
    project_override: Option<&str>,
    options: &RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let project = project_override
        .map(str::to_string)
        .unwrap_or_else(|| sql_project(files));
    let estimates = cocomo_estimates(grand.code, options);
    let mut s = String::new();
    if include_schema {
        s.push_str(concat!(
            "create table metadata (   -- scc-rust v ",
            env!("CARGO_PKG_VERSION"),
            "\n             timestamp text,\n             Project   text,\n             elapsed_s real,\n             estimated_cost real,\n             estimated_schedule_months real,\n             estimated_people real);\ncreate table t        (\n             Project       text   ,\n             Language      text   ,\n             File          text   ,\n             File_dirname  text   ,\n             File_basename text   ,\n             nByte         integer,\n             nBlank        integer,\n             nComment      integer,\n             nCode         integer,\n             nComplexity   integer,\n             nUloc         integer    \n);\n"
        ));
    } else {
        s.push('\n');
    }
    s.push_str("begin transaction;\n");
    let mut insert_count = 0usize;
    for f in sorted_files(files, sort_by) {
        let dirname = file_dirname(&f.path);
        insert_count += 1;
        s.push_str(&format!(
            "insert into t values('{}', '{}', '{}', '{}', '{}', {}, {}, {}, {}, {}, {});\n",
            sql_escape(&project),
            sql_escape(&display_language(f)),
            sql_escape(&f.path),
            sql_escape(&dirname),
            sql_escape(file_name(&f.path)),
            f.bytes,
            f.blanks,
            f.comments,
            f.code,
            f.complexity,
            f.uloc
        ));
        if insert_count == 1000 {
            s.push_str("commit;\nbegin transaction;\n");
            insert_count = 0;
        }
    }
    s.push_str("commit;\nbegin transaction;\n");
    let timestamp = if options.timestamp.is_empty() {
        "1970-01-01 00:00:00"
    } else {
        options.timestamp.as_str()
    };
    s.push_str(&format!(
        "insert into metadata values('{}', '{}', {:.6}, {:.6}, {:.6}, {:.6});\n",
        sql_escape(timestamp),
        sql_escape(&project),
        options.elapsed_seconds,
        estimates.cost,
        estimates.schedule,
        estimates.people
    ));
    s.push_str("commit;");
    if options.locomo {
        let result = locomo_estimate(grand.code, grand.complexity, options);
        s.push_str("\nbegin transaction;");
        s.push_str(&format!(
            "\ninsert into locomo_metadata values('{}', '{}', {:.6}, {:.6}, {:.6}, {:.6}, {:.6}, '{}', {:.6});",
            sql_escape(timestamp),
            sql_escape(&project),
            result.cost,
            result.input_tokens,
            result.output_tokens,
            result.generation_seconds,
            result.review_hours,
            sql_escape(&result.preset),
            result.iteration_factor,
        ));
        s.push_str("\ncommit;");
    }
    s
}
