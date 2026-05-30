use std::fs;

use crate::engine;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const FLAGS: &[(&str, &str, &str)] = &[
    (
        "--character",
        "-m",
        "calculate max and mean characters per line",
    ),
    ("--percent", "-p", "include percentage values in output"),
    (
        "--uloc",
        "-u",
        "calculate the number of unique lines of code (ULOC) for the project",
    ),
    (
        "--dryness",
        "-a",
        "calculate the DRYness of the project (implies --uloc)",
    ),
    ("--binary", "", "disable binary file detection"),
    ("--by-file", "", "display output for every file"),
    (
        "--ci",
        "",
        "enable CI output settings where stdout is ASCII",
    ),
    ("--no-ignore", "", "disables .ignore file logic"),
    ("--no-scc-ignore", "", "disables .sccignore file logic"),
    ("--no-gitignore", "", "disables .gitignore file logic"),
    ("--no-gitmodule", "", "disables .gitmodules file logic"),
    (
        "--count-ignore",
        "",
        "set to allow .gitignore and .ignore files to be counted",
    ),
    ("--debug", "", "enable debug output"),
    ("--exclude-dir", "", "directories to exclude"),
    (
        "--file-gc-count",
        "",
        "number of files to parse before turning the GC on",
    ),
    (
        "--file-list-queue-size",
        "",
        "the size of the queue of files found and ready to be read into memory",
    ),
    (
        "--file-process-job-workers",
        "",
        "number of workers that process files collecting stats",
    ),
    (
        "--file-summary-job-queue-size",
        "",
        "the size of the queue used to hold processed file statistics",
    ),
    (
        "--directory-walker-job-workers",
        "",
        "controls the maximum number of workers which will walk the directory tree",
    ),
    ("--format", "-f", "set output format"),
    ("--include-ext", "-i", "limit to file extensions"),
    ("--exclude-ext", "-x", "ignore file extensions"),
    ("--exclude-file", "-n", "ignore files with matching names"),
    (
        "--languages",
        "-l",
        "print supported languages and extensions",
    ),
    (
        "--avg-wage",
        "",
        "average wage value used for basic COCOMO calculation",
    ),
    ("--overhead", "", "set the overhead multiplier"),
    ("--eaf", "", "effort adjustment factor"),
    (
        "--sloccount-format",
        "",
        "print a more SLOCCount like COCOMO calculation",
    ),
    ("--no-cocomo", "", "remove COCOMO calculation output"),
    ("--cocomo-project-type", "", "change COCOMO model type"),
    ("--no-size", "", "remove size calculation output"),
    (
        "--no-hborder",
        "",
        "remove horizontal borders between sections",
    ),
    ("--size-unit", "", "set size unit"),
    (
        "--no-complexity",
        "-c",
        "skip calculation of code complexity",
    ),
    (
        "--no-duplicates",
        "-d",
        "remove duplicate files from stats and output",
    ),
    ("--min-gen", "-z", "identify minified or generated files"),
    ("--min", "", "identify minified files"),
    ("--gen", "", "identify generated files"),
    (
        "--generated-markers",
        "",
        "string markers in head of generated files",
    ),
    ("--help", "-h", "help for scc"),
    ("--no-min-gen", "", "ignore minified or generated files"),
    ("--no-min", "", "ignore minified files"),
    ("--no-gen", "", "ignore generated files"),
    (
        "--min-gen-line-length",
        "",
        "minified/generated average line threshold",
    ),
    (
        "--not-match",
        "-M",
        "ignore files and directories matching regular expression",
    ),
    ("--output", "-o", "output filename"),
    ("--sort", "-s", "column to sort by"),
    ("--trace", "-t", "enable trace output"),
    ("--verbose", "-v", "verbose output"),
    ("--version", "", "version for scc"),
    ("--wide", "-w", "wider output with additional statistics"),
    ("--no-large", "", "ignore large files"),
    ("--include-symlinks", "", "count symlink files"),
    ("--large-line-count", "", "large-file line threshold"),
    ("--large-byte-count", "", "large-file byte threshold"),
    ("--count-as", "", "count extension as language"),
    ("--format-multi", "", "multiple format output"),
    ("--sql-project", "", "SQL project identifier"),
    ("--remap-unknown", "", "remap unknown files by content"),
    ("--remap-all", "", "remap every file by content"),
    ("--currency-symbol", "", "set currency symbol"),
    (
        "--locomo",
        "",
        "enable LOCOMO (LLM Output COst MOdel) cost estimation",
    ),
    (
        "--cost-comparison",
        "",
        "show both COCOMO and LOCOMO estimates side by side",
    ),
    (
        "--locomo-preset",
        "",
        "LOCOMO model preset [large, medium, small, local]",
    ),
    (
        "--locomo-review",
        "",
        "human review minutes per line of code for LOCOMO estimate",
    ),
    (
        "--locomo-config",
        "",
        "LOCOMO power-user config \"tokensPerLine,inputPerLine,complexityWeight,iterations,iterationWeight\"",
    ),
    (
        "--locomo-input-price",
        "",
        "LOCOMO cost per 1M input tokens in dollars (overrides preset)",
    ),
    (
        "--locomo-output-price",
        "",
        "LOCOMO cost per 1M output tokens in dollars (overrides preset)",
    ),
    (
        "--locomo-tps",
        "",
        "LOCOMO output tokens per second (overrides preset)",
    ),
    (
        "--locomo-cycles",
        "",
        "override estimated LLM iteration cycles (default: calculated from complexity)",
    ),
    (
        "--mcp",
        "",
        "start as an MCP (Model Context Protocol) server over stdio",
    ),
];

const VALUE_FLAGS: &[&str] = &[
    "--avg-wage",
    "--cocomo-project-type",
    "--count-as",
    "--currency-symbol",
    "--directory-walker-job-workers",
    "--eaf",
    "--exclude-dir",
    "--exclude-ext",
    "--exclude-file",
    "--file-gc-count",
    "--file-list-queue-size",
    "--file-process-job-workers",
    "--file-summary-job-queue-size",
    "--format",
    "--format-multi",
    "--generated-markers",
    "--include-ext",
    "--large-byte-count",
    "--large-line-count",
    "--locomo-config",
    "--locomo-cycles",
    "--locomo-input-price",
    "--locomo-output-price",
    "--locomo-preset",
    "--locomo-review",
    "--locomo-tps",
    "--min-gen-line-length",
    "--not-match",
    "--output",
    "--overhead",
    "--remap-all",
    "--remap-unknown",
    "--shell",
    "--size-unit",
    "--sort",
    "--sql-project",
];

const SHORT_VALUE_FLAGS: &[&str] = &["-f", "-i", "-M", "-n", "-o", "-s", "-x"];
const SHORT_BOOL_FLAGS: &[&str] = &[
    "-a", "-c", "-d", "-h", "-l", "-m", "-p", "-t", "-u", "-v", "-w", "-z",
];

const BOOL_FLAGS: &[&str] = &[
    "--binary",
    "--by-file",
    "--character",
    "--ci",
    "--cost-comparison",
    "--count-ignore",
    "--debug",
    "--dryness",
    "--gen",
    "--help",
    "--include-symlinks",
    "--languages",
    "--locomo",
    "--min",
    "--min-gen",
    "--mcp",
    "--no-cocomo",
    "--no-complexity",
    "--no-duplicates",
    "--no-gen",
    "--no-gitignore",
    "--no-gitmodule",
    "--no-hborder",
    "--no-ignore",
    "--no-large",
    "--no-min",
    "--no-min-gen",
    "--no-scc-ignore",
    "--no-size",
    "--percent",
    "--sloccount-format",
    "--trace",
    "--uloc",
    "--verbose",
    "--version",
    "--wide",
];

pub fn run(mut argv: Vec<String>) -> i32 {
    argv = expand_at_file(argv);
    argv = normalize_equals_flags(argv);
    argv = match expand_short_flags(argv) {
        Ok(argv) => argv,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let args = &argv[1..];

    if args.iter().any(|arg| arg == "--version") {
        println!("scc-rust version {}", VERSION);
        return 0;
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return 0;
    }

    if args.len() == 3 && args[0] == "completion" && args[1] == "--shell" {
        return completion(&args[2]);
    }

    if let Some(bad) = args
        .iter()
        .find(|arg| arg.starts_with("--") && !known_long_flag(arg))
    {
        eprintln!("Error: unknown flag: {}", bad);
        print_suggestions(bad.trim_start_matches('-'));
        return 1;
    }

    match engine::run(args) {
        Ok(()) => 0,
        Err(err) => {
            if err.starts_with("file or directory could not be read:") {
                println!("{}", err);
            } else {
                eprintln!("{}", err);
            }
            1
        }
    }
}

fn normalize_equals_flags(argv: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::with_capacity(argv.len());
    for (index, arg) in argv.into_iter().enumerate() {
        if index > 0 {
            if let Some((flag, value)) = arg.split_once('=') {
                if VALUE_FLAGS.contains(&flag) {
                    normalized.push(flag.to_string());
                    normalized.push(value.to_string());
                    continue;
                }
                if BOOL_FLAGS.contains(&flag) {
                    match value.to_ascii_lowercase().as_str() {
                        "true" => normalized.push(flag.to_string()),
                        "false" => {}
                        _ => normalized.push(arg),
                    }
                    continue;
                }
            }
        }
        normalized.push(arg);
    }
    normalized
}

fn expand_short_flags(argv: Vec<String>) -> Result<Vec<String>, String> {
    let mut expanded = Vec::with_capacity(argv.len());
    let mut expect_value = false;
    for (index, arg) in argv.into_iter().enumerate() {
        if index == 0 {
            expanded.push(arg);
            continue;
        }

        if expect_value {
            expanded.push(arg);
            expect_value = false;
            continue;
        }

        if arg.starts_with("--") {
            expect_value = VALUE_FLAGS.contains(&arg.split('=').next().unwrap_or(&arg));
            expanded.push(arg);
            continue;
        }

        if !arg.starts_with('-') || arg == "-" {
            expanded.push(arg);
            continue;
        }

        if SHORT_VALUE_FLAGS.contains(&arg.as_str()) {
            expanded.push(arg);
            expect_value = true;
            continue;
        }
        if SHORT_BOOL_FLAGS.contains(&arg.as_str()) {
            expanded.push(arg);
            continue;
        }

        expand_short_cluster(&arg, &mut expanded)?;
    }
    Ok(expanded)
}

fn expand_short_cluster(arg: &str, expanded: &mut Vec<String>) -> Result<(), String> {
    for (index, ch) in arg.char_indices().skip(1) {
        let short = format!("-{ch}");
        if SHORT_BOOL_FLAGS.contains(&short.as_str()) {
            expanded.push(short);
            continue;
        }
        if SHORT_VALUE_FLAGS.contains(&short.as_str()) {
            expanded.push(short);
            let value_start = index + ch.len_utf8();
            if value_start < arg.len() {
                expanded.push(arg[value_start..].to_string());
            }
            return Ok(());
        }
        return Err(format!(
            "Error: unknown shorthand flag: '{}' in -{}",
            ch,
            &arg[index..]
        ));
    }
    Ok(())
}

fn expand_at_file(argv: Vec<String>) -> Vec<String> {
    let mut expanded = Vec::new();
    for (index, arg) in argv.into_iter().enumerate() {
        if index > 0 && arg.starts_with('@') {
            let path = arg.trim_start_matches('@');
            match fs::read_to_string(path) {
                Ok(contents) => expanded.extend(contents.split_whitespace().map(str::to_string)),
                Err(err) => {
                    println!("Error reading flags from a file: {}", err);
                    std::process::exit(1);
                }
            }
        } else {
            expanded.push(arg);
        }
    }
    expanded
}

fn print_help() {
    println!("Succinct Code Counter (Rust). Count lines of code in a directory with complexity estimation.");
    println!("Version {}\n", VERSION);
    println!("Usage:\n  scc [flags] [files or directories]\n");
    println!("Flags:");
    for (long, short, help) in FLAGS {
        if short.is_empty() {
            println!("      {:<26} {}", long, help);
        } else {
            println!("  {}, {:<22} {}", short, long, help);
        }
    }
}

fn completion(shell: &str) -> i32 {
    match shell {
        "bash" => print_bash_completion(),
        "zsh" => print_zsh_completion(),
        "fish" => print_fish_completion(),
        "powershell" => print_powershell_completion(),
        other => {
            eprintln!("Error printing shell completion: Unknown shell: {}", other);
            0
        }
    }
}

fn print_bash_completion() -> i32 {
    println!("# bash completion for scc                                  -*- shell-script -*-");
    println!("_scc()");
    println!("{{");
    println!("    local cur");
    println!("    cur=\"${{COMP_WORDS[COMP_CWORD]}}\"");
    println!(
        "    COMPREPLY=( $(compgen -W '{}' -- \"$cur\") )",
        completion_words()
    );
    println!("}}");
    println!("complete -F _scc scc");
    0
}

fn print_zsh_completion() -> i32 {
    println!("#compdef scc");
    println!("# zsh completion for scc                                  -*- shell-script -*-");
    println!("_scc() {{");
    println!("  _arguments \\");
    for (index, (long, short, help)) in FLAGS.iter().enumerate() {
        let suffix = if index + 1 == FLAGS.len() { "" } else { " \\" };
        if short.is_empty() {
            println!("    '{}[{}]'{}", long, completion_escape(help), suffix);
        } else {
            println!(
                "    '{{{},{}}}[{}]'{}",
                short,
                long,
                completion_escape(help),
                suffix
            );
        }
    }
    println!("}}");
    println!("compdef _scc scc");
    0
}

fn print_fish_completion() -> i32 {
    println!("# fish completion for scc                                  -*- shell-script -*-");
    println!("complete -c scc -f");
    println!("complete -c scc -f -a completion -d 'generate shell completions'");
    for (long, short, help) in FLAGS {
        let long = long.trim_start_matches('-');
        let help = completion_escape(help);
        if short.is_empty() {
            println!("complete -c scc -f -l {long} -d '{help}'");
        } else {
            println!(
                "complete -c scc -f -s {} -l {long} -d '{help}'",
                short.trim_start_matches('-')
            );
        }
    }
    0
}

fn print_powershell_completion() -> i32 {
    println!(
        "# powershell completion for scc                                  -*- shell-script -*-"
    );
    println!("Register-ArgumentCompleter -Native -CommandName scc -ScriptBlock {{");
    println!("    param($wordToComplete, $commandAst, $cursorPosition)");
    println!("    @(");
    for word in completion_word_vec() {
        println!("        '{}'", completion_escape(word));
    }
    println!("    ) | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{");
    println!(
        "        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)"
    );
    println!("    }}");
    println!("}}");
    0
}

fn completion_word_vec() -> Vec<&'static str> {
    let mut words = Vec::with_capacity(FLAGS.len() * 2 + 1);
    words.push("completion");
    for (long, short, _) in FLAGS {
        words.push(*long);
        if !short.is_empty() {
            words.push(*short);
        }
    }
    words
}

fn completion_words() -> String {
    completion_word_vec().join(" ")
}

fn completion_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

fn levenshtein(a: &str, b: &str) -> usize {
    let mut costs: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut last = i;
        costs[0] = i + 1;
        for (j, cb) in b.chars().enumerate() {
            let old = costs[j + 1];
            costs[j + 1] = if ca == cb {
                last
            } else {
                1 + last.min(costs[j]).min(old)
            };
            last = old;
        }
    }
    costs[b.len()]
}

fn known_long_flag(arg: &str) -> bool {
    let name = arg.split('=').next().unwrap_or(arg);
    FLAGS.iter().any(|(long, _, _)| *long == name)
}

fn print_suggestions(name: &str) {
    let mut candidates: Vec<(&str, usize)> = FLAGS
        .iter()
        .map(|(long, _, _)| {
            (
                long.trim_start_matches('-'),
                levenshtein(name, long.trim_start_matches('-')),
            )
        })
        .collect();
    candidates.sort_by_key(|(_, distance)| *distance);
    if let Some((candidate, distance)) = candidates.first() {
        if *distance <= 4 {
            eprintln!("Did you mean --{}?", candidate);
        }
    }
}
