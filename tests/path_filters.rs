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

    let regex_not_match = Command::new(bin())
        .args([
            "--by-file",
            "--not-match",
            "drop\\.rs$",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(regex_not_match.status.success());
    assert!(!String::from_utf8_lossy(&regex_not_match.stdout).contains("drop.rs"));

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

#[test]
fn target_directory_is_not_excluded_unless_requested_or_ignored() {
    let dir = std::env::temp_dir().join(format!("scc-rust-target-dir-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("target")).unwrap();
    fs::write(dir.join("main.rs"), "fn main(){}\n").unwrap();
    fs::write(dir.join("target/build.rs"), "fn build(){}\n").unwrap();

    let default = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    let stdout = String::from_utf8_lossy(&default.stdout);
    assert!(
        stdout.contains("Rust,2,2,0,0,0"),
        "target/ is not in original scc's default exclude-dir list: {stdout}"
    );

    let excluded = Command::new(bin())
        .args([
            "-f",
            "csv",
            "--exclude-dir",
            "target",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(excluded.status.success());
    let stdout = String::from_utf8_lossy(&excluded.stdout);
    assert!(
        stdout.contains("Rust,1,1,0,0,0"),
        "--exclude-dir target should still suppress target/: {stdout}"
    );
}

#[test]
fn worker_flags_are_accepted_and_keep_output_deterministic() {
    let dir = std::env::temp_dir().join(format!("scc-rust-workers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("nested")).unwrap();
    fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    fs::write(dir.join("nested").join("b.rs"), "fn b() {}\n").unwrap();

    let single = Command::new(bin())
        .args([
            "--by-file",
            "--file-process-job-workers",
            "1",
            "--directory-walker-job-workers",
            "1",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(single.status.success());

    let parallel = Command::new(bin())
        .args([
            "--by-file",
            "--file-process-job-workers",
            "4",
            "--directory-walker-job-workers",
            "4",
            "--file-list-queue-size",
            "32",
            "--file-summary-job-queue-size",
            "32",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(parallel.status.success());
    assert_eq!(
        String::from_utf8_lossy(&single.stdout),
        String::from_utf8_lossy(&parallel.stdout)
    );

    let zero_process_workers = Command::new(bin())
        .args(["--file-process-job-workers", "0", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(zero_process_workers.status.success());
    assert!(
        !String::from_utf8_lossy(&zero_process_workers.stdout).contains("Rust"),
        "worker count zero should match original scc's empty result: {}",
        String::from_utf8_lossy(&zero_process_workers.stdout)
    );
}

#[test]
fn count_ignore_matches_original_default_and_opt_in() {
    let dir = std::env::temp_dir().join(format!("scc-rust-count-ignore-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(".gitignore"), "# git\n/target\n").unwrap();
    fs::write(dir.join(".ignore"), "# ignore\n/tmp\n").unwrap();
    fs::write(dir.join(".dockerignore"), "# docker\n/tmp\n").unwrap();

    let default = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    let stdout = String::from_utf8_lossy(&default.stdout);
    assert!(
        !csv_has_language(&stdout, "gitignore"),
        "gitignore should be skipped unless --count-ignore: {stdout}"
    );
    assert!(
        !csv_has_language(&stdout, "ignore"),
        "ignore should be skipped unless --count-ignore: {stdout}"
    );
    assert!(
        stdout.contains("Docker ignore,"),
        "original only suppresses gitignore/ignore, not Docker ignore: {stdout}"
    );

    let counted = Command::new(bin())
        .args([
            "--by-file",
            "--count-ignore",
            "-f",
            "csv",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(counted.status.success());
    let stdout = String::from_utf8_lossy(&counted.stdout);
    assert!(csv_has_language(&stdout, "gitignore"), "stdout={stdout}");
    assert!(csv_has_language(&stdout, "ignore"), "stdout={stdout}");
}

#[test]
fn gitmodules_paths_are_ignored_unless_disabled() {
    let dir = std::env::temp_dir().join(format!("scc-rust-gitmodules-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("vendor/lib")).unwrap();
    fs::create_dir_all(dir.join("app")).unwrap();
    fs::write(
        dir.join(".gitmodules"),
        "[submodule \"lib\"]\n\tpath = vendor/lib\n\turl = https://example.invalid/lib.git\n",
    )
    .unwrap();
    fs::write(dir.join("vendor/lib/lib.rs"), "fn vendored() {}\n").unwrap();
    fs::write(dir.join("app/main.rs"), "fn main() {}\n").unwrap();

    let default = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    let stdout = String::from_utf8_lossy(&default.stdout);
    assert!(
        stdout.contains("Rust,1,1,0,0,0"),
        ".gitmodules path should suppress vendored file by default: {stdout}"
    );

    let disabled = Command::new(bin())
        .args(["-f", "csv", "--no-gitmodule", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(disabled.status.success());
    let stdout = String::from_utf8_lossy(&disabled.stdout);
    assert!(
        stdout.contains("Rust,2,2,0,0,0"),
        "--no-gitmodule should restore submodule files like original scc: {stdout}"
    );
}

fn csv_has_language(stdout: &str, language: &str) -> bool {
    stdout
        .lines()
        .skip(1)
        .any(|line| line.split(',').next() == Some(language))
}

#[test]
fn sort_flag_orders_summary_and_by_file_output() {
    let dir = std::env::temp_dir().join(format!("scc-rust-sort-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("small.rs"), "fn small() {}\n").unwrap();
    fs::write(
        dir.join("large.go"),
        "package main\nfunc one() {}\nfunc two() {}\n",
    )
    .unwrap();

    let summary = Command::new(bin())
        .args(["-f", "csv", "--sort", "code", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(summary.status.success());
    let stdout = String::from_utf8_lossy(&summary.stdout);
    assert_eq!(first_csv_language(&stdout), Some("Go"));

    let by_file = Command::new(bin())
        .args([
            "--by-file",
            "-f",
            "csv",
            "--sort",
            "code",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(by_file.status.success());
    let stdout = String::from_utf8_lossy(&by_file.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC")
    );
    assert!(
        first_csv_data_line(&stdout).is_some_and(|line| line.contains("large.go")),
        "stdout={stdout}"
    );
}

#[test]
fn character_flag_reports_max_and_mean_line_lengths_in_tabular_output() {
    let dir = std::env::temp_dir().join(format!("scc-rust-character-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.rs"), "abc\ndefgh\n\n").unwrap();

    let output = Command::new(bin())
        .args(["--character", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let character_row = stdout
        .lines()
        .find(|line| line.starts_with("MaxLine / MeanLine"))
        .unwrap_or_else(|| panic!("missing character row in output:\n{stdout}"));
    let values = character_row
        .split_whitespace()
        .filter_map(|part| part.parse::<usize>().ok())
        .collect::<Vec<_>>();
    assert_eq!(values, vec![5, 4], "stdout={stdout}");

    let csv = Command::new(bin())
        .args(["--character", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(csv.status.success());
    let stdout = String::from_utf8_lossy(&csv.stdout);
    assert!(
        !stdout.contains("MaxLine") && !stdout.contains("MeanLine"),
        "csv should remain compatible with original scc: {stdout}"
    );
    assert!(
        !stdout
            .lines()
            .next()
            .unwrap_or_default()
            .contains("Generated"),
        "plain csv should not include generated/minified columns: {stdout}"
    );
}

#[test]
fn tabular_output_flags_affect_wide_percent_and_footers() {
    let dir = std::env::temp_dir().join(format!("scc-rust-format-flags-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.rs"), "fn main() {}\n// c\n\n").unwrap();
    fs::write(dir.join("b.go"), "package main\nfunc main() {}\n").unwrap();

    let wide = Command::new(bin())
        .args(["--wide", "--percent", "--ci", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(wide.status.success());
    let stdout = String::from_utf8_lossy(&wide.stdout);
    assert!(stdout.contains("Complexity/Lines"), "stdout={stdout}");
    assert!(stdout.contains("Percentage"), "stdout={stdout}");
    assert!(stdout.contains("Total"), "stdout={stdout}");
    assert!(
        stdout.contains("Estimated Cost to Develop"),
        "stdout={stdout}"
    );
    assert!(stdout.contains("Processed "), "stdout={stdout}");
    assert!(
        stdout.lines().any(|line| line.starts_with("---")),
        "--ci should use ASCII horizontal borders: {stdout}"
    );

    let cost_flags = Command::new(bin())
        .args([
            "--avg-wage",
            "120000",
            "--overhead",
            "1.5",
            "--currency-symbol",
            "EUR",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(cost_flags.status.success());
    let stdout = String::from_utf8_lossy(&cost_flags.stdout);
    assert!(
        stdout.contains("Estimated Cost to Develop (organic) EUR"),
        "COCOMO value flags should affect tabular output: {stdout}"
    );

    let project_type = Command::new(bin())
        .args([
            "--eaf",
            "2",
            "--cocomo-project-type",
            "embedded",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(project_type.status.success());
    let stdout = String::from_utf8_lossy(&project_type.stdout);
    assert!(
        stdout.contains("Estimated Cost to Develop (embedded)")
            && stdout.contains("Estimated Schedule Effort (embedded)")
            && stdout.contains("Estimated People Required (embedded)"),
        "project type should be reflected in COCOMO footer: {stdout}"
    );

    let custom_project = Command::new(bin())
        .args([
            "--cocomo-project-type",
            "custom,1,1,1,1",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(custom_project.status.success());
    let stdout = String::from_utf8_lossy(&custom_project.stdout);
    assert!(
        stdout.contains("Estimated Cost to Develop (custom,1,1,1,1)"),
        "valid custom project types should keep their label: {stdout}"
    );

    let fallback_project = Command::new(bin())
        .args([
            "--cocomo-project-type",
            "doesnotexist",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(fallback_project.status.success());
    let stdout = String::from_utf8_lossy(&fallback_project.stdout);
    assert!(
        stdout.contains("Estimated Cost to Develop (organic)"),
        "invalid project types should fall back to organic like original scc: {stdout}"
    );

    let sloccount = Command::new(bin())
        .args(["--sloccount-format", "--ci", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(sloccount.status.success());
    let stdout = String::from_utf8_lossy(&sloccount.stdout);
    assert!(
        stdout.contains("Total Physical Source Lines of Code (SLOC)")
            && stdout.contains("Development Effort Estimate, Person-Years")
            && stdout.contains("average salary = $56286/year, overhead = 2.40"),
        "SLOCCount COCOMO footer should use original-shaped fields: {stdout}"
    );

    let binary_size = Command::new(bin())
        .args([
            "--no-cocomo",
            "--size-unit",
            "binary",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(binary_size.status.success());
    let stdout = String::from_utf8_lossy(&binary_size.stdout);
    assert!(
        stdout.contains("megabytes (BINARY)"),
        "binary size unit should affect size footer: {stdout}"
    );

    let imaginary_size = Command::new(bin())
        .args([
            "--no-cocomo",
            "--size-unit",
            "xkcd-imaginary",
            "--ci",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(imaginary_size.status.success());
    let stdout = String::from_utf8_lossy(&imaginary_size.stdout);
    assert!(
        stdout.contains("used in quantum computing")
            && stdout.contains("¯\\_(ツ)_/¯ megabytes (XKCD-IMAGINARY)"),
        "xkcd imaginary size unit should match original-shaped joke output: {stdout}"
    );

    let suppressed = Command::new(bin())
        .args(["--no-cocomo", "--no-size", "--ci", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(suppressed.status.success());
    let stdout = String::from_utf8_lossy(&suppressed.stdout);
    assert!(stdout.contains("Total"), "stdout={stdout}");
    assert!(!stdout.contains("Estimated Cost"), "stdout={stdout}");
    assert!(!stdout.contains("Processed "), "stdout={stdout}");
    assert_eq!(
        stdout
            .lines()
            .filter(|line| !line.is_empty() && line.bytes().all(|b| b == b'-'))
            .count(),
        4,
        "suppressed footers should not leave an extra trailing separator: {stdout}"
    );

    let no_border = Command::new(bin())
        .args(["--no-hborder", "--ci", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(no_border.status.success());
    let stdout = String::from_utf8_lossy(&no_border.stdout);
    assert!(
        !stdout
            .lines()
            .any(|line| !line.is_empty() && line.bytes().all(|b| b == b'-')),
        "--no-hborder should suppress separator rows: {stdout}"
    );
}

#[test]
fn ignore_files_filter_paths_and_disable_flags_restore_each_source() {
    let dir = std::env::temp_dir().join(format!("scc-rust-ignore-rules-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("ignored")).unwrap();
    fs::create_dir_all(dir.join("build")).unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join(".gitignore"), "ignored/\n/root.rs\n").unwrap();
    fs::write(dir.join(".ignore"), "build/\n").unwrap();
    fs::write(dir.join(".sccignore"), "src/hidden.rs\n").unwrap();
    fs::write(dir.join("root.rs"), "fn root() {}\n").unwrap();
    fs::write(dir.join("ignored").join("a.rs"), "fn ignored() {}\n").unwrap();
    fs::write(dir.join("build").join("b.rs"), "fn build() {}\n").unwrap();
    fs::write(dir.join("src").join("hidden.rs"), "fn hidden() {}\n").unwrap();
    fs::write(dir.join("src").join("keep.rs"), "fn keep() {}\n").unwrap();

    let default = by_file_csv(&dir, &[]);
    assert!(default.contains("src/keep.rs"), "stdout={default}");
    assert!(!default.contains("root.rs"), "stdout={default}");
    assert!(!default.contains("ignored/a.rs"), "stdout={default}");
    assert!(!default.contains("build/b.rs"), "stdout={default}");
    assert!(!default.contains("src/hidden.rs"), "stdout={default}");

    let no_gitignore = by_file_csv(&dir, &["--no-gitignore"]);
    assert!(no_gitignore.contains("root.rs"), "stdout={no_gitignore}");
    assert!(
        no_gitignore.contains("ignored/a.rs"),
        "stdout={no_gitignore}"
    );
    assert!(
        !no_gitignore.contains("build/b.rs"),
        "stdout={no_gitignore}"
    );
    assert!(
        !no_gitignore.contains("src/hidden.rs"),
        "stdout={no_gitignore}"
    );

    let no_ignore = by_file_csv(&dir, &["--no-ignore"]);
    assert!(no_ignore.contains("build/b.rs"), "stdout={no_ignore}");
    assert!(!no_ignore.contains("root.rs"), "stdout={no_ignore}");
    assert!(!no_ignore.contains("ignored/a.rs"), "stdout={no_ignore}");
    assert!(!no_ignore.contains("src/hidden.rs"), "stdout={no_ignore}");

    let no_scc_ignore = by_file_csv(&dir, &["--no-scc-ignore"]);
    assert!(
        no_scc_ignore.contains("src/hidden.rs"),
        "stdout={no_scc_ignore}"
    );
    assert!(!no_scc_ignore.contains("root.rs"), "stdout={no_scc_ignore}");
    assert!(
        !no_scc_ignore.contains("ignored/a.rs"),
        "stdout={no_scc_ignore}"
    );
    assert!(
        !no_scc_ignore.contains("build/b.rs"),
        "stdout={no_scc_ignore}"
    );
}

#[test]
fn anchored_directory_wildcard_gitignore_keeps_root_files() {
    let dir =
        std::env::temp_dir().join(format!("scc-rust-root-dir-wildcard-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("generated")).unwrap();
    fs::write(dir.join(".gitignore"), "/*/\n").unwrap();
    fs::write(dir.join("root.rs"), "fn root() {}\n").unwrap();
    fs::write(dir.join("generated").join("hidden.rs"), "fn hidden() {}\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(
        stdout.contains("root.rs"),
        "directory-only wildcard should not ignore root files: {stdout}"
    );
    assert!(
        !stdout.contains("generated/hidden.rs"),
        "directory-only wildcard should still ignore child directories: {stdout}"
    );
}

#[test]
fn anchored_file_wildcard_matches_root_only() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-root-file-wildcard-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("nested")).unwrap();
    fs::write(dir.join(".gitignore"), "/*.yml\n").unwrap();
    fs::write(dir.join("root.yml"), "root: true\n").unwrap();
    fs::write(dir.join("nested").join("ci.yml"), "nested: true\n").unwrap();
    fs::write(dir.join("keep.yaml"), "keep: true\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(!stdout.contains("root.yml"), "stdout={stdout}");
    assert!(stdout.contains("nested/ci.yml"), "stdout={stdout}");
    assert!(stdout.contains("keep.yaml"), "stdout={stdout}");
}

#[test]
fn gitignore_character_classes_and_escapes_match_original() {
    let dir = std::env::temp_dir().join(format!("scc-rust-gitignore-esc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join(".gitignore"),
        "file[0-9].rs\nspace\\ name.rs\n\\#literal.rs\n",
    )
    .unwrap();
    fs::write(dir.join("file1.rs"), "fn digit() {}\n").unwrap();
    fs::write(dir.join("filex.rs"), "fn keep() {}\n").unwrap();
    fs::write(dir.join("space name.rs"), "fn spaced() {}\n").unwrap();
    fs::write(dir.join("#literal.rs"), "fn hash() {}\n").unwrap();

    let default = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    let stdout = String::from_utf8_lossy(&default.stdout);
    assert!(stdout.contains("filex.rs"), "stdout={stdout}");
    assert!(!stdout.contains("file1.rs"), "stdout={stdout}");
    assert!(!stdout.contains("space name.rs"), "stdout={stdout}");
    assert!(!stdout.contains("#literal.rs"), "stdout={stdout}");

    let disabled = Command::new(bin())
        .args([
            "--by-file",
            "--no-gitignore",
            "-f",
            "csv",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(disabled.status.success());
    let stdout = String::from_utf8_lossy(&disabled.stdout);
    assert!(stdout.contains("file1.rs"), "stdout={stdout}");
    assert!(stdout.contains("space name.rs"), "stdout={stdout}");
    assert!(stdout.contains("#literal.rs"), "stdout={stdout}");
}

#[test]
fn ignore_negation_reincludes_later_matching_paths() {
    let dir = std::env::temp_dir().join(format!("scc-rust-ignore-negation-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(".gitignore"), "*.rs\n!keep.rs\n").unwrap();
    fs::write(dir.join("drop.rs"), "fn drop() {}\n").unwrap();
    fs::write(dir.join("keep.rs"), "fn keep() {}\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(stdout.contains("keep.rs"), "stdout={stdout}");
    assert!(!stdout.contains("drop.rs"), "stdout={stdout}");
}

#[test]
fn ignore_negation_reincludes_root_directories() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-ignore-root-dir-negation-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join(".gitignore"), "/*\n!/*/\n").unwrap();
    fs::write(dir.join("root.txt"), "root\n").unwrap();
    fs::write(dir.join("src").join("main.rs"), "fn main() {}\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(
        stdout.contains("src/main.rs"),
        "negated root directories should be traversed: {stdout}"
    );
    assert!(!stdout.contains("root.txt"), "stdout={stdout}");
}

#[test]
fn ignore_negation_reincludes_nested_directory_name() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-ignore-nested-dir-negation-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("fixtures/.dart_tool")).unwrap();
    fs::write(dir.join(".gitignore"), ".dart_tool/\n").unwrap();
    fs::write(dir.join("fixtures/.gitignore"), "!.dart_tool\n").unwrap();
    fs::write(
        dir.join("fixtures/.dart_tool/package_config.json"),
        "{\"ok\":true}\n",
    )
    .unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(
        stdout.contains("package_config.json"),
        "nested negation should reinclude the directory and its children: {stdout}"
    );
}

#[test]
fn ignore_negation_reincludes_directory_path_children() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-ignore-path-dir-negation-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("templates/.idea/runConfigurations")).unwrap();
    fs::write(dir.join(".gitignore"), ".idea/\n!templates/**/.idea\n").unwrap();
    fs::write(
        dir.join("templates/.idea/runConfigurations/app.xml"),
        "<app />\n",
    )
    .unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(
        stdout.contains("app.xml"),
        "path negation should reinclude directory children: {stdout}"
    );
}

#[test]
fn ignore_double_star_matches_zero_or_more_directories() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-ignore-double-star-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("fixtures/nested")).unwrap();
    fs::write(dir.join(".gitignore"), "*.hcl\n!fixtures/**/*.hcl\n").unwrap();
    fs::write(dir.join("drop.hcl"), "drop = true\n").unwrap();
    fs::write(dir.join("fixtures/config.hcl"), "keep = true\n").unwrap();
    fs::write(dir.join("fixtures/nested/config.hcl"), "keep = true\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(!stdout.contains("drop.hcl"), "stdout={stdout}");
    assert!(stdout.contains("fixtures/config.hcl"), "stdout={stdout}");
    assert!(
        stdout.contains("fixtures/nested/config.hcl"),
        "stdout={stdout}"
    );
}

#[test]
fn ignore_double_star_slash_respects_component_boundaries() {
    let dir = std::env::temp_dir().join(format!(
        "scc-rust-ignore-double-star-boundary-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("examples/app/about")).unwrap();
    fs::create_dir_all(dir.join("examples/app/out")).unwrap();
    fs::write(dir.join(".gitignore"), "examples/**/out/*\n").unwrap();
    fs::write(dir.join("examples/app/about/profile.tsx"), "export {}\n").unwrap();
    fs::write(dir.join("examples/app/out/page.tsx"), "export {}\n").unwrap();

    let stdout = by_file_csv(&dir, &[]);
    assert!(stdout.contains("about/profile.tsx"), "stdout={stdout}");
    assert!(!stdout.contains("out/page.tsx"), "stdout={stdout}");
}

fn by_file_csv(dir: &std::path::Path, extra_args: &[&str]) -> String {
    let mut args = vec!["--by-file", "-f", "csv"];
    args.extend_from_slice(extra_args);
    args.push(dir.to_str().unwrap());
    let output = Command::new(bin()).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn first_csv_language(stdout: &str) -> Option<&str> {
    stdout
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.split(',').next())
}

fn first_csv_data_line(stdout: &str) -> Option<&str> {
    stdout.lines().skip(1).find(|line| !line.trim().is_empty())
}
