use std::process::Command;

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn help_version_and_mcp_visibility() {
    let out = Command::new(bin()).arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("--mcp"));
    assert!(stdout.contains("--format"));

    let out = Command::new(bin()).arg("--version").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("3.7.0"));
}

#[test]
fn unknown_flag_suggestions_match_go_contract() {
    let out = Command::new(bin()).arg("--farmat").output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("Error: unknown flag: --farmat"));
    assert!(stderr.contains("The most similar flag of --farmat is:\n\t--format"));
}

#[test]
fn flags_file_expands_lines() {
    let dir = std::env::temp_dir().join(format!("scc-rust-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.rs");
    std::fs::write(&source, "// c\nfn main() {}\n").unwrap();
    let flags = dir.join("flags.txt");
    std::fs::write(&flags, format!("--format\njson\n{}", source.display())).unwrap();
    let out = Command::new(bin())
        .arg(format!("@{}", flags.display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("\"Language\":\"Rust\""));
}

#[test]
fn mcp_is_documented_residual_failure() {
    let out = Command::new(bin()).arg("--mcp").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr)
        .unwrap()
        .contains("out of scope"));
}
