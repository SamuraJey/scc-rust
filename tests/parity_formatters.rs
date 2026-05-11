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
        .contains("generated_by"));
}
