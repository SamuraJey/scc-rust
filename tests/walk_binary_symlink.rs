use std::{fs, process::Command};

fn bin() -> String {
    env!("CARGO_BIN_EXE_scc").to_string()
}

#[test]
fn symlinks_are_skipped_unless_requested() {
    let dir = std::env::temp_dir().join(format!("scc-rust-symlink-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let target = dir.join("target.rs");
    let link = dir.join("linked.rs");
    fs::write(&target, "fn target() {}\n").unwrap();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(&target, &link).unwrap();

    let skipped = Command::new(bin())
        .args(["--by-file", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(skipped.status.success());
    let stdout = String::from_utf8_lossy(&skipped.stdout);
    assert!(stdout.contains("target.rs"));
    assert!(!stdout.contains("linked.rs"));

    let included = Command::new(bin())
        .args(["--by-file", "--include-symlinks", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(included.status.success());
    assert!(String::from_utf8_lossy(&included.stdout).contains("linked.rs"));
}

#[test]
fn invalid_utf8_files_are_skipped_unless_binary_flag_is_set() {
    let dir = std::env::temp_dir().join(format!("scc-rust-binary-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("blob.rs");
    fs::write(&binary, [0xff, 0xfe, 0xfd, 0x00]).unwrap();

    let skipped = Command::new(bin())
        .args(["--by-file", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(skipped.status.success());
    assert!(!String::from_utf8_lossy(&skipped.stdout).contains("blob.rs"));

    let included = Command::new(bin())
        .args(["--by-file", "--binary", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(included.status.success());
    let stdout = String::from_utf8_lossy(&included.stdout);
    assert!(stdout.contains("blob.rs"));
    assert!(
        stdout.contains("blob.rs,1,1,0,0,0,4,0"),
        "--binary should count invalid UTF-8 bytes like original scc: {stdout}"
    );
}

#[test]
fn nul_on_blank_line_is_skipped_as_binary() {
    let dir = std::env::temp_dir().join(format!("scc-rust-nul-csv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("test.csv");
    fs::write(&csv, b"header\n\n\0").unwrap();

    let skipped = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(skipped.status.success());
    let stdout = String::from_utf8_lossy(&skipped.stdout);
    assert!(
        !stdout.contains("test.csv"),
        "NUL bytes should trigger binary suppression even when Go misses NUL from blank state: {stdout}"
    );
}
