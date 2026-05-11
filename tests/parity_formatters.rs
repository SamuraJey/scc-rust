use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn formatter_smoke_matrix() {
    let fixture = "fixtures/simple";
    for fmt in [
        "tabular",
        "wide",
        "json",
        "json2",
        "csv",
        "csv-stream",
        "cloc-yaml",
        "cloc-yml",
        "html",
        "html-table",
        "sql",
        "sql-insert",
        "openmetrics",
    ] {
        let out = Command::new(bin())
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["--ci", "-f", fmt, fixture])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "format {fmt} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("Rust") || stdout.contains("scc-rust"),
            "format {fmt} emitted unexpected stdout: {stdout}"
        );
    }
}

#[test]
fn output_and_format_multi_write_files() {
    let dir = std::env::temp_dir().join(format!("scc-rust-format-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let csv_out = dir.join("out.csv");
    let json_out = dir.join("out.json");
    let yaml_out = dir.join("out.yml");

    let out = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "-f",
            "csv",
            "-o",
            csv_out.to_str().unwrap(),
            "fixtures/simple",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(fs::read_to_string(&csv_out)
        .unwrap()
        .contains("Language,Lines,Code"));

    let out = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "--format-multi",
            &format!(
                "json:{},cloc-yaml:{}",
                json_out.display(),
                yaml_out.display()
            ),
            "fixtures/simple",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(fs::read_to_string(&json_out)
        .unwrap()
        .contains("\"Name\":\"Rust\""));
    assert!(fs::read_to_string(&yaml_out)
        .unwrap()
        .contains("https://github.com/boyter/scc/"));
}

#[test]
fn formatter_structures_follow_original_shapes() {
    let fixture = "fixtures/simple";

    let json = run_format(fixture, "json", &[]);
    assert!(json.starts_with("[{\"Name\":\"Rust\""), "json={json}");
    assert!(json.contains("\"CodeBytes\":0"), "json={json}");
    assert!(json.contains("\"Files\":[]"), "json={json}");
    assert!(json.contains("\"LineLength\":null"), "json={json}");

    let json_by_file = run_format(fixture, "json", &["--by-file"]);
    assert!(
        json_by_file.contains("\"PossibleLanguages\":[\"Rust\"]"),
        "json={json_by_file}"
    );
    assert!(json_by_file.contains("\"Filename\":\"main.rs\""));
    assert!(json_by_file.contains("\"Generated\":false"));

    let json2 = run_format(fixture, "json2", &[]);
    assert!(json2.starts_with("{\"languageSummary\":["));
    assert!(json2.contains("\"estimatedCost\":"));

    let yaml = run_format(fixture, "cloc-yaml", &[]);
    assert!(yaml.starts_with("# https://github.com/boyter/scc/"));
    assert!(yaml.contains("version: 3.7.0"));
    assert!(yaml.contains("SUM:\n  code:"));

    let csv_stream = run_format(fixture, "csv-stream", &[]);
    assert!(csv_stream.starts_with(
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,Uloc\n"
    ));
    assert!(csv_stream.contains("\"main.rs\""));

    let html_table = run_format(fixture, "html-table", &["--by-file"]);
    assert!(html_table.starts_with("<table id=\"scc-table\">"));
    assert!(html_table.contains("<th>Bytes</th>"));
    assert!(html_table.contains("<td>fixtures/simple/main.rs</td>"));

    let openmetrics = run_format(fixture, "openmetrics", &["--by-file"]);
    assert!(openmetrics.starts_with("# TYPE scc_files gauge"));
    assert!(openmetrics.contains("scc_code{language=\"Rust\",file=\"fixtures/simple/main.rs\"}"));
    assert!(openmetrics.ends_with("# EOF"));

    let sql = run_format(fixture, "sql", &[]);
    assert!(sql.starts_with("create table metadata"));
    assert!(sql.contains("create table t"));
    assert!(sql.contains("insert into t values"));

    let sql_project = run_format(fixture, "sql", &["--sql-project", "demo-project"]);
    assert!(
        sql_project.contains("insert into t values('demo-project',"),
        "sql={sql_project}"
    );
    assert!(
        sql_project.contains("insert into metadata values('1970-01-01 00:00:00', 'demo-project'"),
        "sql={sql_project}"
    );
}

fn run_format(fixture: &str, format: &str, extra: &[&str]) -> String {
    let out = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(extra)
        .args(["-f", format, fixture])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "format {format} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
