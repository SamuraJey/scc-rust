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
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("results written to {}\n", csv_out.display())
    );
    assert!(fs::read_to_string(&csv_out)
        .unwrap()
        .contains("Language,Lines,Code"));

    let dir_output = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-o", dir.to_str().unwrap(), "fixtures/simple"])
        .output()
        .unwrap();
    assert!(
        dir_output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&dir_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&dir_output.stdout),
        format!("results written to {}\n", dir.display())
    );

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
fn format_name_and_multi_rules_are_original_compatible() {
    let dir = std::env::temp_dir().join(format!("scc-rust-format-multi-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let json_out = dir.join("upper.json");
    let unknown_out = dir.join("unknown.out");
    let csv_stream_target = dir.join("csv-stream.out");

    let upper = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--format", "JSON", "fixtures/simple"])
        .output()
        .unwrap();
    assert!(
        upper.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&upper.stderr)
    );
    assert!(
        String::from_utf8_lossy(&upper.stdout).starts_with("[{\"Name\":\"Rust\""),
        "uppercase --format should be accepted like original scc"
    );

    let unknown_format = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--format", "NOPE", "fixtures/simple"])
        .output()
        .unwrap();
    assert!(
        unknown_format.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&unknown_format.stderr)
    );
    let unknown_stdout = String::from_utf8_lossy(&unknown_format.stdout);
    assert!(
        unknown_stdout.contains("Language") && unknown_stdout.contains("Rust"),
        "unknown --format should fall back to the original tabular output: {unknown_stdout}"
    );

    let out = Command::new(bin())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "--format-multi",
            &format!(
                "malformed,NOPE:stdout,NOPE:{},JSON:{},json:too:many:colons,csv-stream:{}",
                unknown_out.display(),
                json_out.display(),
                csv_stream_target.display()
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

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.starts_with(
            "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,Uloc\n"
        ),
        "csv-stream in format-multi should keep original stdout side effect: {stdout}"
    );
    assert!(
        stdout.ends_with("\n\n"),
        "unknown stdout format should append the original blank line: {stdout:?}"
    );
    assert_eq!(
        fs::read_to_string(&unknown_out).unwrap(),
        "",
        "unknown file format should create an empty file like original scc"
    );
    assert!(fs::read_to_string(&json_out)
        .unwrap()
        .starts_with("[{\"Name\":\"Rust\""));
    assert!(
        !csv_stream_target.exists(),
        "csv-stream format-multi target is ignored by original scc"
    );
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

    let html = run_format(fixture, "html", &[]);
    assert!(
        html.starts_with("<html lang=\"en\"><head><meta charset=\"utf-8\" /><title>scc html output</title><style>table { border-collapse: collapse; }td, th { border: 1px solid #999; padding: 0.5rem; text-align: left;}</style></head><body><table id=\"scc-table\">"),
        "html={html}"
    );
    assert!(
        html.contains("<th colspan=\"9\">Estimated Cost to Develop (organic) $103<br>"),
        "html={html}"
    );
    assert!(html.ends_with("</body></html>\n"), "html={html}");

    let html_without_cost = run_format(fixture, "html", &["--no-cocomo"]);
    assert!(
        !html_without_cost.contains("Estimated Cost to Develop"),
        "html={html_without_cost}"
    );

    let locomo = run_format(fixture, "tabular", &["--locomo"]);
    assert!(locomo.contains("LOCOMO LLM Cost Estimate (medium)"));
    assert!(locomo.contains("Tokens Required (in/out)"));

    let locomo_json2 = run_format(fixture, "json2", &["--locomo"]);
    assert!(locomo_json2.contains("\"estimatedLLMCost\":"));
    assert!(locomo_json2.contains("\"estimatedLLMPreset\":\"medium\""));

    let openmetrics = run_format(fixture, "openmetrics", &["--by-file"]);
    assert!(openmetrics.starts_with("# TYPE scc_files gauge"));
    assert!(openmetrics.contains("scc_code{language=\"Rust\",file=\"fixtures/simple/main.rs\"}"));
    assert!(openmetrics.ends_with("# EOF"));

    let sql = run_format(fixture, "sql", &[]);
    assert!(sql.starts_with("create table metadata"));
    assert!(sql.contains("create table t"));
    assert!(sql.contains("insert into t values"));
    assert!(sql.contains("insert into t values('fixtures/simple',"));

    let sql_project = run_format(fixture, "sql", &["--sql-project", "demo-project"]);
    assert!(
        sql_project.contains("insert into t values('demo-project',"),
        "sql={sql_project}"
    );
    assert!(
        sql_project.contains("insert into metadata values('")
            && sql_project.contains("', 'demo-project',"),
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
