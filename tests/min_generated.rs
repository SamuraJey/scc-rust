use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn generated_and_minified_flags_mark_and_filter_files() {
    let dir = std::env::temp_dir().join(format!("scc-rust-min-gen-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("normal.rs"), "fn normal() {}\n").unwrap();
    fs::write(
        dir.join("generated.rs"),
        "// DO NOT EDIT\nfn generated() {}\n",
    )
    .unwrap();
    fs::write(dir.join("minified.rs"), format!("{}\n", "a".repeat(80))).unwrap();

    let marked = Command::new(bin())
        .args([
            "--min-gen",
            "--min-gen-line-length",
            "40",
            "-f",
            "csv",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        marked.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&marked.stderr)
    );
    let stdout = String::from_utf8_lossy(&marked.stdout);
    assert!(stdout.contains("Generated,Minified"));
    assert!(stdout.contains("Rust,4,3,1,0,0,"));
    assert!(stdout.ends_with(",1,1\n"), "stdout={stdout}");

    let filtered = Command::new(bin())
        .args([
            "--no-min-gen",
            "--min-gen-line-length",
            "40",
            "--by-file",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(filtered.status.success());
    let stdout = String::from_utf8_lossy(&filtered.stdout);
    assert!(stdout.contains("normal.rs"));
    assert!(!stdout.contains("generated.rs"));
    assert!(!stdout.contains("minified.rs"));
}
