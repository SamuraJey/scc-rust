use std::fs;

use crate::engine;

const VERSION: &str = "3.7.0";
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
    ("--locomo", "", "enable LOCOMO cost estimation"),
    (
        "--cost-comparison",
        "",
        "show COCOMO and LOCOMO estimates side by side",
    ),
    ("--locomo-preset", "", "LOCOMO model preset"),
    ("--locomo-review", "", "human review minutes per line"),
    ("--locomo-config", "", "LOCOMO power-user config"),
    (
        "--locomo-input-price",
        "",
        "LOCOMO cost per 1M input tokens",
    ),
    (
        "--locomo-output-price",
        "",
        "LOCOMO cost per 1M output tokens",
    ),
    ("--locomo-tps", "", "LOCOMO output tokens per second"),
    (
        "--locomo-cycles",
        "",
        "override estimated LLM iteration cycles",
    ),
    (
        "--mcp",
        "",
        "start as an MCP (Model Context Protocol) server over stdio",
    ),
];

pub fn run(mut argv: Vec<String>) -> i32 {
    argv = expand_at_file(argv);
    let args = &argv[1..];

    if args.iter().any(|arg| arg == "--mcp") {
        eprintln!("Error: --mcp server mode is not implemented by scc-rust stage one");
        return 1;
    }

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("scc version {}", VERSION);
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
            eprintln!("{}", err);
            1
        }
    }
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
    println!("Sloc, Cloc and Code. Count lines of code in a directory with complexity estimation.");
    println!("Version {}", VERSION);
    println!("Ben Boyter <ben@boyter.org> + Contributors\n");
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
        "bash" | "zsh" | "fish" | "powershell" => {
            println!("# scc-rust completion placeholder for {}", shell);
            0
        }
        other => {
            eprintln!("Error printing shell completion: Unknown shell: {}", other);
            0
        }
    }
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
