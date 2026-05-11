use std::{fs, process::Command};
use tempfile::tempdir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_scc")
}

#[test]
fn help_version_and_mcp_contract_are_visible() {
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("scc [flags] [files or directories]"));
    assert!(stdout.contains("--mcp"));

    let version = Command::new(bin()).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("scc version"));

    let mcp = Command::new(bin()).arg("--mcp").output().unwrap();
    assert_eq!(mcp.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&mcp.stderr).contains("not implemented"));
}

#[test]
fn flags_file_and_basic_counting_work() {
    let td = tempdir().unwrap();
    let src = td.path().join("main.go");
    fs::write(&src, "package main\n\n// hi\nfunc main() {\n}\n").unwrap();
    let flags = td.path().join("flags.txt");
    fs::write(&flags, format!("--ci\n-f\ncsv\n{}\n", src.display())).unwrap();
    let out = Command::new(bin())
        .arg(format!("@{}", flags.display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Language,Files,Lines"));
    assert!(stdout.contains("Go,1,5,1,1,3"));
}

#[test]
fn parser_errors_and_completion_have_stable_contracts() {
    let bad = Command::new(bin()).arg("--farmat").output().unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--format"));

    for shell in ["bash", "zsh", "fish", "powershell"] {
        let out = Command::new(bin())
            .args(["completion", "--shell", shell])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains(shell));
    }
    let invalid = Command::new(bin())
        .args(["completion", "--shell", "nope"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(1));
}
