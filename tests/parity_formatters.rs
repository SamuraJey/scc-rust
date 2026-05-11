use std::process::Command;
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
        assert!(!out.stdout.is_empty(), "format {fmt} emitted no stdout");
    }
}
