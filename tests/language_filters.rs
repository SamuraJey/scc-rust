use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn languages_lists_known_extensions() {
    let out = Command::new(bin()).arg("--languages").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Go (go)"));
    assert!(stdout.contains("Rust (rs)"));
}

#[test]
fn include_exclude_ext_and_count_as_affect_counted_languages() {
    let dir = std::env::temp_dir().join(format!("scc-rust-filter-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.rs"), "// r\nfn main() {}\n").unwrap();
    fs::write(dir.join("main.go"), "// g\npackage main\n").unwrap();
    fs::write(dir.join("view.tpl"), "hello\n").unwrap();

    let only_rust = Command::new(bin())
        .args(["--include-ext", "rs", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(only_rust.status.success());
    let stdout = String::from_utf8_lossy(&only_rust.stdout);
    assert!(stdout.contains("Rust"));
    assert!(!stdout.contains("Go"));

    let no_go = Command::new(bin())
        .args(["--exclude-ext", "go", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(no_go.status.success());
    let stdout = String::from_utf8_lossy(&no_go.stdout);
    assert!(stdout.contains("Rust"));
    assert!(!stdout.contains("Go"));

    let count_as = Command::new(bin())
        .args(["--count-as", "tpl:HTML", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(count_as.status.success());
    assert!(String::from_utf8_lossy(&count_as.stdout).contains("HTML"));
}
