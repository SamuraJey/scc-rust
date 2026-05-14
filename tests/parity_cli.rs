use std::process::Command;

#[test]
fn exposes_help_version_locomo_and_rejects_unported_mcp_flag() {
    let bin = env!("CARGO_BIN_EXE_scc");
    let help = Command::new(bin).arg("--help").output().expect("run help");
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("--format"));
    assert!(stdout.contains("Succinct Code Counter (Rust)"));
    assert!(!stdout.contains("+ Contributors"));
    assert!(stdout.contains("--locomo"));
    assert!(stdout.contains("--cost-comparison"));
    assert!(!stdout.contains("--mcp"));

    let mcp = Command::new(bin).arg("--mcp").output().expect("run mcp");
    assert!(!mcp.status.success());
    assert!(String::from_utf8_lossy(&mcp.stderr).contains("unknown flag: --mcp"));

    let uppercase_version = Command::new(bin).arg("-V").output().expect("run -V");
    assert!(!uppercase_version.status.success());
    assert!(String::from_utf8_lossy(&uppercase_version.stderr)
        .contains("unknown shorthand flag: 'V' in -V"));
}

#[test]
fn expands_at_flags_file() {
    let dir = std::env::temp_dir().join(format!("scc-rust-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("sample.rs");
    std::fs::write(&source, "// c\nfn main() {}\n\n").unwrap();
    let flags = dir.join("flags.txt");
    std::fs::write(&flags, source.to_string_lossy().as_bytes()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .arg(format!("@{}", flags.display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("Rust"));
}

#[test]
fn supports_equals_form_for_value_flags() {
    let dir = std::env::temp_dir().join(format!("scc-rust-equals-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sample.rs"), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("sample.go"), "package main\n").unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .arg("--format=csv")
        .arg("--include-ext=rs")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("Language,Lines,Code"), "stdout={stdout}");
    assert!(stdout.contains("Rust,"), "stdout={stdout}");
    assert!(!stdout.contains("Go,"), "stdout={stdout}");

    let completion = Command::new(env!("CARGO_BIN_EXE_scc"))
        .args(["completion", "--shell=bash"])
        .output()
        .unwrap();
    assert!(completion.status.success());
    assert!(String::from_utf8_lossy(&completion.stdout).contains("# bash completion for scc"));
}

#[test]
fn supports_original_style_short_flag_clusters_and_inline_values() {
    let bin = env!("CARGO_BIN_EXE_scc");
    let fixture = "fixtures/simple";

    let inline_format = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-fjson", fixture])
        .output()
        .unwrap();
    assert!(
        inline_format.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&inline_format.stderr)
    );
    assert!(
        String::from_utf8_lossy(&inline_format.stdout).starts_with("[{\"Name\":\"Rust\""),
        "stdout={}",
        String::from_utf8_lossy(&inline_format.stdout)
    );

    let clustered = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-cw", fixture])
        .output()
        .unwrap();
    assert!(clustered.status.success());
    assert!(
        String::from_utf8_lossy(&clustered.stdout).contains("Complexity/Lines"),
        "stdout={}",
        String::from_utf8_lossy(&clustered.stdout)
    );

    let inline_exclude = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-xrs", fixture])
        .output()
        .unwrap();
    assert!(inline_exclude.status.success());
    assert!(
        !String::from_utf8_lossy(&inline_exclude.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&inline_exclude.stdout)
    );

    let invalid_cluster = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-abc", fixture])
        .output()
        .unwrap();
    assert!(!invalid_cluster.status.success());
    assert!(String::from_utf8_lossy(&invalid_cluster.stderr)
        .contains("unknown shorthand flag: 'b' in -bc"));
}

#[test]
fn supports_equals_form_for_boolean_flags() {
    let dir = std::env::temp_dir().join(format!("scc-rust-bool-equals-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sample.rs"), "fn main() {}\n").unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .args(["--ci=true", "--no-cocomo=true", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.lines().any(|line| line.starts_with("---")),
        "--ci=true should enable ASCII borders: {stdout}"
    );
    assert!(
        !stdout.contains("Estimated Cost to Develop"),
        "--no-cocomo=true should suppress COCOMO footer: {stdout}"
    );

    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .args(["--no-size=false", "--ci=true", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Processed "),
        "--no-size=false should leave the default size footer enabled: {stdout}"
    );
}

#[test]
fn cli_value_edges_follow_original_flag_parsing() {
    let bin = env!("CARGO_BIN_EXE_scc");
    let fixture = "fixtures/simple";

    let missing_format = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .arg("--format")
        .output()
        .unwrap();
    assert!(!missing_format.status.success());
    assert!(String::from_utf8_lossy(&missing_format.stderr)
        .contains("Error: flag needs an argument: --format"));

    let negative_wage = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--avg-wage", "-1", fixture])
        .output()
        .unwrap();
    assert!(
        negative_wage.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&negative_wage.stderr)
    );
    assert!(
        String::from_utf8_lossy(&negative_wage.stdout)
            .contains("Estimated Cost to Develop (organic) $0"),
        "stdout={}",
        String::from_utf8_lossy(&negative_wage.stdout)
    );

    let negative_gc = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--file-gc-count", "-1", fixture])
        .output()
        .unwrap();
    assert!(
        negative_gc.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&negative_gc.stderr)
    );
    assert!(
        String::from_utf8_lossy(&negative_gc.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&negative_gc.stdout)
    );
}

#[test]
fn lenient_parser_edges_match_original_execution() {
    let bin = env!("CARGO_BIN_EXE_scc");
    let fixture = "fixtures/simple";

    let malformed_count_as = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--count-as", "bad,rs:Go", fixture])
        .output()
        .unwrap();
    assert!(malformed_count_as.status.success());
    let stdout = String::from_utf8_lossy(&malformed_count_as.stdout);
    assert!(stdout.contains("Go"), "stdout={stdout}");
    assert!(!stdout.contains("Rust"), "stdout={stdout}");

    let malformed_remap = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--remap-all", "bad", fixture])
        .output()
        .unwrap();
    assert!(malformed_remap.status.success());
    assert!(
        String::from_utf8_lossy(&malformed_remap.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&malformed_remap.stdout)
    );

    let negative_large_without_filter = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--large-line-count", "-1", fixture])
        .output()
        .unwrap();
    assert!(negative_large_without_filter.status.success());
    assert!(String::from_utf8_lossy(&negative_large_without_filter.stdout).contains("Rust"));

    let negative_large_with_filter = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--no-large", "--large-line-count", "-1", fixture])
        .output()
        .unwrap();
    assert!(negative_large_with_filter.status.success());
    assert!(
        !String::from_utf8_lossy(&negative_large_with_filter.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&negative_large_with_filter.stdout)
    );

    let negative_minified_threshold = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--min-gen", "--min-gen-line-length", "-1", fixture])
        .output()
        .unwrap();
    assert!(negative_minified_threshold.status.success());
    assert!(
        String::from_utf8_lossy(&negative_minified_threshold.stdout).contains("Rust (min)"),
        "stdout={}",
        String::from_utf8_lossy(&negative_minified_threshold.stdout)
    );

    let zero_directory_workers = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--directory-walker-job-workers", "0", fixture])
        .output()
        .unwrap();
    assert!(zero_directory_workers.status.success());
    assert!(String::from_utf8_lossy(&zero_directory_workers.stdout).contains("Rust"));

    let zero_process_workers = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--file-process-job-workers", "0", fixture])
        .output()
        .unwrap();
    assert!(zero_process_workers.status.success());
    assert!(
        !String::from_utf8_lossy(&zero_process_workers.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&zero_process_workers.stdout)
    );

    let empty_format_multi = Command::new(bin)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--format-multi", "", fixture])
        .output()
        .unwrap();
    assert!(empty_format_multi.status.success());
    assert!(String::from_utf8_lossy(&empty_format_multi.stdout).contains("Rust"));
}

#[test]
fn missing_input_path_is_reported_like_original() {
    let missing = format!(
        "scc-rust-missing-input-{}-{}",
        std::process::id(),
        "does-not-exist"
    );
    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .arg(&missing)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("file or directory could not be read: {missing}\n")
    );
}

#[test]
fn invalid_not_match_regex_logs_original_style_error_and_continues() {
    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--not-match", "[", "fixtures/simple"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("Rust"),
        "stdout={}",
        String::from_utf8_lossy(&out.stdout)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("ERROR "), "stderr={stderr}");
    assert!(
        stderr.contains("error parsing regexp: missing closing ]: `[`"),
        "stderr={stderr}"
    );
}

#[test]
fn debug_trace_and_verbose_flags_are_accepted() {
    let fixture = "fixtures/simple";

    let debug = Command::new(env!("CARGO_BIN_EXE_scc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--debug", "--no-size", "--no-cocomo", fixture])
        .output()
        .unwrap();
    assert!(
        debug.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&debug.stderr)
    );
    let stdout = String::from_utf8_lossy(&debug.stdout);
    assert!(stdout.contains("DEBUG "), "stdout={stdout}");
    assert!(stdout.contains(": Path Deny List: "), "stdout={stdout}");
    assert!(
        stdout.contains(": milliseconds to build formatted string: "),
        "stdout={stdout}"
    );
    assert!(stdout.contains("Rust"), "stdout={stdout}");

    let trace = Command::new(env!("CARGO_BIN_EXE_scc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--trace", "--no-size", "--no-cocomo", fixture])
        .output()
        .unwrap();
    assert!(trace.status.success());
    let stdout = String::from_utf8_lossy(&trace.stdout);
    assert!(stdout.contains("TRACE "), "stdout={stdout}");
    assert!(
        stdout.contains("fixtures/simple/main.rs line 1 ended with state: 1: counted as comment"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("nanoseconds process: fixtures/simple/main.rs: "),
        "stdout={stdout}"
    );

    let verbose = Command::new(env!("CARGO_BIN_EXE_scc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--verbose", "--no-size", "--no-cocomo", fixture])
        .output()
        .unwrap();
    assert!(verbose.status.success());
    assert!(String::from_utf8_lossy(&verbose.stdout).contains("Rust"));
}

#[test]
fn unknown_flag_suggests_format() {
    let out = Command::new(env!("CARGO_BIN_EXE_scc"))
        .arg("--farmat")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown flag: --farmat"));
    assert!(stderr.contains("--format"));
}

#[test]
fn completion_outputs_shell_specific_scripts() {
    let bin = env!("CARGO_BIN_EXE_scc");
    for (shell, marker) in [
        ("bash", "# bash completion for scc"),
        ("zsh", "#compdef scc"),
        ("fish", "# fish completion for scc"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let out = Command::new(bin)
            .args(["completion", "--shell", shell])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains(marker), "shell={shell} stdout={stdout}");
        assert!(stdout.contains("format"), "shell={shell} stdout={stdout}");
        assert!(
            !stdout.contains("placeholder"),
            "completion output should not be a placeholder: {stdout}"
        );
    }

    let unknown = Command::new(bin)
        .args(["completion", "--shell", "unknown"])
        .output()
        .unwrap();
    assert!(unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr)
        .contains("Error printing shell completion: Unknown shell: unknown"));
}
