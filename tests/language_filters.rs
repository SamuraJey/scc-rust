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
    assert!(
        stdout.lines().count() >= 350,
        "expected generated language database coverage, got {} lines",
        stdout.lines().count()
    );
    assert!(stdout.contains("C# (cs,csx)"));
    assert!(stdout.contains("CSS (css)"));
    assert!(stdout.contains("Dockerfile (dockerfile,dockerfile)"));
    assert!(stdout.contains("Makefile (makefile,mak,mk,bp,makefile,gnumakefile)"));
    assert!(stdout.contains("YAML (yaml,yml)"));
    assert!(stdout.contains("Zig (zig)"));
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

#[test]
fn compound_extension_falls_back_to_known_suffix() {
    let dir = std::env::temp_dir().join(format!("scc-rust-compound-ext-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("pubspec.lock.json"), "{\"ok\":true}\n").unwrap();

    let out = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("JSON,") && stdout.contains("pubspec.lock.json"),
        "compound .lock.json files should be counted by their JSON suffix: {stdout}"
    );
}

#[test]
fn remap_all_applies_content_markers_to_detected_files() {
    let dir = std::env::temp_dir().join(format!("scc-rust-remap-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("header.customlang"),
        "/* -*- C++ -*- */\n#define VALUE 1\n",
    )
    .unwrap();
    fs::write(
        dir.join("script.rs"),
        "# python-marker\nprint('this is python-shaped')\n",
    )
    .unwrap();
    fs::write(
        dir.join("rust_marker.rs"),
        "// python-marker\nfn main() { if true { println!(\"x\"); } }\n\n",
    )
    .unwrap();
    fs::write(dir.join("unknown.foo"), "python-marker\nprint('x')\n").unwrap();

    let all = Command::new(bin())
        .args([
            "--remap-all",
            "python-marker:Python",
            "--by-file",
            "-f",
            "csv",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        all.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&all.stderr)
    );
    let stdout = String::from_utf8_lossy(&all.stdout);
    assert!(
        stdout.contains("Python,"),
        "known .rs file should be remapped before extension detection: {stdout}"
    );
    assert!(
        stdout.contains("Python,")
            && stdout
                .lines()
                .any(|line| line.starts_with("Python,") && line.contains(",2,2,0,0,")),
        "remap-all should use original scc's generic remap counter for marker-matched files: {stdout}"
    );
    assert!(
        stdout.lines().any(|line| {
            line.starts_with("Python,")
                && line.contains("rust_marker.rs")
                && line.contains(",3,2,0,1,0,")
        }),
        "remap-all should recount Rust-shaped files with original scc's generic remap counter: {stdout}"
    );
    assert!(
        !stdout.contains("header.customlang"),
        "remap-all should not widen the original source-file candidate set: {stdout}"
    );

    let unknown = Command::new(bin())
        .args([
            "--include-ext",
            "foo",
            "--remap-unknown",
            "python-marker:Python",
            "--by-file",
            "-f",
            "csv",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        unknown.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&unknown.stderr)
    );
    let stdout = String::from_utf8_lossy(&unknown.stdout);
    assert_eq!(
        stdout.trim(),
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC",
        "remap-unknown should not widen include-ext-only unknown files, matching original scc: {stdout}"
    );
}

#[test]
fn generated_database_detection_handles_filenames_shebangs_and_shared_extensions() {
    let dir = std::env::temp_dir().join(format!("scc-rust-language-db-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Dockerfile"), "# c\nFROM scratch\n").unwrap();
    fs::write(dir.join("Makefile"), "# c\nall:\n\ttrue\n").unwrap();
    fs::write(dir.join("LICENSE"), "license text\n").unwrap();
    fs::write(dir.join("app.tsx"), "const value: number = 1;\n").unwrap();
    fs::write(dir.join("module.mjs"), "export const value = 1;\n").unwrap();
    fs::write(dir.join("types.d.ts"), "declare const value: string;\n").unwrap();
    fs::write(dir.join("stub.pyi"), "def f() -> None: ...\n").unwrap();
    fs::write(dir.join("README.markdown"), "# Title\n").unwrap();
    fs::write(
        dir.join("script"),
        "#!/usr/bin/env python3\nprint('hello')\n",
    )
    .unwrap();
    fs::write(dir.join("plain.json"), "{\"ok\": true}\n").unwrap();
    fs::write(
        dir.join("template.json"),
        r#"{
  "AWSTemplateFormatVersion": "2010-09-09",
  "Resources": {"Bucket": {"Type": "AWS::S3::Bucket"}},
  "Outputs": {"Arn": {"Value": {"Fn::GetAtt": ["Bucket", "Arn"]}}},
  "Conditions": {"Enabled": {"Fn::Equals": ["yes", "yes"]}}
}
"#,
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    for expected in [
        "Dockerfile,",
        "Makefile,",
        "License,",
        "TypeScript,",
        "JavaScript,",
        "TypeScript Typings,",
        "Python,",
        "Markdown,",
        "JSON,",
        "CloudFormation (JSON),",
    ] {
        assert!(stdout.contains(expected), "missing {expected} in\n{stdout}");
    }
}

#[test]
fn ambiguous_extension_defaults_match_original_language_choices() {
    let dir = std::env::temp_dir().join(format!("scc-rust-ambiguous-ext-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("paper.tex"), "sample\n").unwrap();
    fs::write(dir.join("template.tt"), "sample\n").unwrap();
    fs::write(dir.join("rules.scl"), "sample\n").unwrap();
    fs::write(
        dir.join("integer-wrap-ignore.scl"),
        "[{unsigned-integer-overflow,signed-integer-overflow}]\ntype:*\ntype:size_t=sanitize\n",
    )
    .unwrap();
    fs::write(dir.join("view.heex"), "sample\n").unwrap();
    fs::write(dir.join("matrix.m"), "sample\n").unwrap();
    fs::write(dir.join("objc.m"), "@interface Foo\n@end\n").unwrap();
    fs::write(
        dir.join("plc.scl"),
        "FUNCTION_BLOCK Demo\nEND_FUNCTION_BLOCK\n",
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["--by-file", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("LaTeX,") && stdout.contains("paper.tex"),
        "generic .tex should default to original scc's LaTeX choice: {stdout}"
    );
    assert!(
        stdout.contains("Treetop,") && stdout.contains("template.tt"),
        "generic .tt should default to original scc's Treetop choice: {stdout}"
    );
    assert!(
        stdout.contains("Scallop,") && stdout.contains("rules.scl"),
        "generic .scl should default to original scc's Scallop choice: {stdout}"
    );
    assert!(
        stdout.contains("Scallop,") && stdout.contains("integer-wrap-ignore.scl"),
        "low-confidence IEC-ish .scl should stay Scallop like original scc: {stdout}"
    );
    assert!(
        stdout.contains("Phoenix LiveView,") && stdout.contains("view.heex"),
        "generic .heex should default to original scc's Phoenix LiveView choice: {stdout}"
    );
    assert!(
        stdout.contains("MATLAB,") && stdout.contains("matrix.m"),
        "generic .m should default to original scc's MATLAB choice: {stdout}"
    );
    assert!(
        stdout.contains("Objective C,") && stdout.contains("objc.m"),
        "Objective-C keywords should still select Objective C for .m files: {stdout}"
    );
    assert!(
        stdout.contains("IEC61131-3,") && stdout.contains("plc.scl"),
        "specific .scl keywords should still select the newer generated language: {stdout}"
    );
}

#[test]
fn c_preprocessor_lines_are_not_global_comments() {
    let dir = std::env::temp_dir().join(format!("scc-rust-c-count-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("main.c"),
        "#include <stdio.h>\n#define X 1\n// comment\n/* block */\nint main() { return X; }\n",
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("C,5,3,2,0"),
        "expected preprocessor lines as code and comments as comments: {stdout}"
    );
}

#[test]
fn multiline_comment_edge_cases_match_original_shapes() {
    let dir = std::env::temp_dir().join(format!("scc-rust-comment-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("block.rs"),
        "/* outer\n\ninner\n*/\nfn main() {}\n",
    )
    .unwrap();
    fs::write(
        dir.join("nested.rs"),
        "/* outer /* inner */ */\nfn main() {}\n",
    )
    .unwrap();
    fs::write(
        dir.join("doc.py"),
        "\"\"\"doc\n\nmore\n\"\"\"\nprint('x')\n",
    )
    .unwrap();
    fs::write(dir.join("comment.lua"), "--[[\ncomment\n]]\nprint('x')\n").unwrap();

    let out = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Lua,4,1,3,0"),
        "Lua prefixed block opener should beat line comment: {stdout}"
    );
    assert!(
        stdout.contains("Python,5,1,4,0"),
        "Python docstring blank line should remain comment: {stdout}"
    );
    assert!(
        stdout.contains("Rust,7,2,5,0"),
        "Rust multiline/nested comments should remain comments: {stdout}"
    );
}

#[test]
fn include_ext_prefers_allowed_extension_over_filename_alias() {
    let dir = std::env::temp_dir().join(format!("scc-rust-include-ext-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("xmake.lua"), "print('x')\n").unwrap();

    let default = Command::new(bin())
        .args(["-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(default.status.success());
    assert!(String::from_utf8_lossy(&default.stdout).contains("XMake,1,1"));

    let allow_lua = Command::new(bin())
        .args(["--include-ext", "lua", "-f", "csv", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(allow_lua.status.success());
    let stdout = String::from_utf8_lossy(&allow_lua.stdout);
    assert!(stdout.contains("Lua,1,1"), "stdout={stdout}");
    assert!(!stdout.contains("XMake"), "stdout={stdout}");
}
