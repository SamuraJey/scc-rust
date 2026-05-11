use std::fs;
use std::process::Command;
use tempfile::TempDir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_scc")
}

#[test]
fn help_version_and_mcp_contract() {
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("--mcp"));
    let version = Command::new(bin()).arg("--version").output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "scc version 3.7.0"
    );
    let mcp = Command::new(bin()).arg("--mcp").output().unwrap();
    assert_eq!(mcp.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&mcp.stderr).contains("not implemented"));
}

#[test]
fn counts_fixture_and_filters() {
    let td = TempDir::new().unwrap();
    fs::write(
        td.path().join("main.go"),
        "package main\n\n// hello\nfunc main() {\n if true { }\n}\n",
    )
    .unwrap();
    fs::write(td.path().join("skip.py"), "# comment\nprint('x')\n").unwrap();
    let out = Command::new(bin())
        .args(["--ci", "--include-ext", "go", td.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Go"));
    assert!(!stdout.contains("Python"));
}

#[test]
fn format_multi_and_at_flags() {
    let td = TempDir::new().unwrap();
    fs::write(td.path().join("lib.rs"), "fn main() {}\n").unwrap();
    let csv = td.path().join("out.csv");
    let flags = td.path().join("flags.txt");
    fs::write(
        &flags,
        format!(
            "--format-multi\njson:stdout,csv:{}\n{}\n",
            csv.display(),
            td.path().display()
        ),
    )
    .unwrap();
    let out = Command::new(bin())
        .arg(format!("@{}", flags.display()))
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Rust"));
    assert!(fs::read_to_string(csv).unwrap().contains("Language,Files"));
}

#[test]
fn parser_errors_and_completion_are_explicit() {
    let bad = Command::new(bin()).arg("--farmat").output().unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Did you mean --format?"));
    let completion = Command::new(bin())
        .args(["completion", "--shell", "bash"])
        .output()
        .unwrap();
    assert!(completion.status.success());
    assert!(String::from_utf8_lossy(&completion.stdout).contains("scc"));
}
