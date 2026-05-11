use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn exclude_file_dir_not_match_and_large_filters_work() {
    let dir = std::env::temp_dir().join(format!("scc-rust-path-filter-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("skipme")).unwrap();
    fs::write(dir.join("keep.rs"), "fn main() {}\n").unwrap();
    fs::write(dir.join("drop.rs"), "fn drop_me() {}\n").unwrap();
    fs::write(dir.join("skipme").join("hidden.rs"), "fn hidden() {}\n").unwrap();
    fs::write(dir.join("Cargo.lock"), "fn lock() {}\n").unwrap();
    fs::write(dir.join("huge.rs"), "a\nb\nc\n").unwrap();

    let excluded = Command::new(bin())
        .args([
            "--by-file",
            "--exclude-file",
            "drop.rs",
            "--exclude-dir",
            "skipme",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(excluded.status.success());
    let stdout = String::from_utf8_lossy(&excluded.stdout);
    assert!(stdout.contains("keep.rs"));
    assert!(!stdout.contains("drop.rs"));
    assert!(!stdout.contains("hidden.rs"));
    assert!(!stdout.contains("Cargo.lock"));

    let not_match = Command::new(bin())
        .args(["--by-file", "--not-match", "drop", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(not_match.status.success());
    assert!(!String::from_utf8_lossy(&not_match.stdout).contains("drop.rs"));

    let no_large = Command::new(bin())
        .args([
            "--by-file",
            "--no-large",
            "--large-line-count",
            "2",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(no_large.status.success());
    let stdout = String::from_utf8_lossy(&no_large.stdout);
    assert!(!stdout.contains("huge.rs"));
}
