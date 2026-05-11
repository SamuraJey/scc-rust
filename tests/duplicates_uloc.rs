use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn no_duplicates_suppresses_duplicate_file_stats() {
    let dir = std::env::temp_dir().join(format!("scc-rust-dupes-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.rs"), "fn same() {}\n").unwrap();
    fs::write(dir.join("b.rs"), "fn same() {}\n").unwrap();

    let default = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    assert!(String::from_utf8_lossy(&default.stdout).contains("Rust,2,2,0,0,0,26,2,0"));

    let deduped = Command::new(bin())
        .args(["--no-duplicates", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(deduped.status.success());
    assert!(String::from_utf8_lossy(&deduped.stdout).contains("Rust,1,1,0,0,0,13,1,0"));
}

#[test]
fn uloc_and_dryness_enable_unique_code_counts() {
    let dir = std::env::temp_dir().join(format!("scc-rust-uloc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.rs"), "fn a() {}\nfn a() {}\nfn b() {}\n").unwrap();

    for flag in ["--uloc", "--dryness"] {
        let out = Command::new(bin())
            .args([flag, "-f", "csv", dir.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(String::from_utf8_lossy(&out.stdout).contains("Rust,3,3,0,0,0,30,1,2"));
    }
}
