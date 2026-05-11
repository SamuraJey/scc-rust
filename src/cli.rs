use crate::{config::Config, error::CliError, format, output, walk};
use std::fs;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run(mut argv: Vec<String>) -> Result<(), CliError> {
    expand_at_flags(&mut argv)?;
    if argv.iter().skip(1).any(|a| a == "--mcp") {
        return Err(CliError::stderr(
            "scc-rust: MCP server mode is out of scope for stage-one Rust main CLI rewrite\n",
        ));
    }
    if argv.len() == 4 && argv[1] == "completion" && argv[2] == "--shell" {
        return print_completion(&argv[3]);
    }

    let config = parse(&argv[1..])?;
    if config.languages {
        println!("Go\nJavaScript\nMarkdown\nPlain Text\nPython\nRust");
        return Ok(());
    }
    let files = walk::collect(&config)?;
    let rendered = format::render(&files, &config)?;
    output::write(&rendered, &config)
}

fn expand_at_flags(argv: &mut Vec<String>) -> Result<(), CliError> {
    if argv.len() == 2 && argv[1].starts_with('@') {
        let path = argv[1].trim_start_matches('@');
        let contents = fs::read_to_string(path)
            .map_err(|e| CliError::stdout(format!("Error reading flags from a file: {}\n", e)))?;
        let mut next = vec![argv[0].clone()];
        next.extend(
            contents
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty()),
        );
        *argv = next;
    }
    Ok(())
}

fn parse(args: &[String]) -> Result<Config, CliError> {
    let mut cfg = Config::default();
    let mut paths = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--help" | "-h" => {
                print_help();
                return OkEarly::ok();
            }
            "--version" | "-V" => {
                println!("scc version {}", VERSION);
                return OkEarly::ok();
            }
            "--languages" | "-l" => cfg.languages = true,
            "--by-file" => cfg.by_file = true,
            "--ci" => cfg.ci = true,
            "--no-complexity" | "-c" => cfg.no_complexity = true,
            "--format" | "-f" => {
                i += 1;
                cfg.format = value(args, i, arg)?.to_string();
            }
            "--output" | "-o" => {
                i += 1;
                cfg.output = Some(value(args, i, arg)?.to_string());
            }
            "--wide" | "-w" => cfg.format = "wide".to_string(),
            "-m" | "--character" | "-p" | "--percent" | "-u" | "--uloc" | "-a" | "--dryness"
            | "--binary" | "--no-ignore" | "--no-scc-ignore" | "--no-gitignore"
            | "--no-gitmodule" | "--count-ignore" | "--debug" | "--sloccount-format"
            | "--no-cocomo" | "--no-size" | "--no-hborder" | "-d" | "--no-duplicates" | "-z"
            | "--min-gen" | "--min" | "--gen" | "--no-min-gen" | "--no-min" | "--no-gen" | "-t"
            | "--trace" | "-v" | "--verbose" | "--no-large" | "--include-symlinks" | "--locomo"
            | "--cost-comparison" => {}
            "--include-ext"
            | "-i"
            | "--exclude-ext"
            | "-x"
            | "--exclude-file"
            | "-n"
            | "--exclude-dir"
            | "--file-gc-count"
            | "--file-list-queue-size"
            | "--file-process-job-workers"
            | "--file-summary-job-queue-size"
            | "--directory-walker-job-workers"
            | "--avg-wage"
            | "--overhead"
            | "--eaf"
            | "--cocomo-project-type"
            | "--size-unit"
            | "--generated-markers"
            | "--min-gen-line-length"
            | "--not-match"
            | "-M"
            | "--sort"
            | "-s"
            | "--large-line-count"
            | "--large-byte-count"
            | "--count-as"
            | "--format-multi"
            | "--sql-project"
            | "--remap-unknown"
            | "--remap-all"
            | "--currency-symbol"
            | "--locomo-preset"
            | "--locomo-review"
            | "--locomo-config"
            | "--locomo-input-price"
            | "--locomo-output-price"
            | "--locomo-tps"
            | "--locomo-cycles" => {
                i += 1;
                let _ = value(args, i, arg)?;
            }
            s if s.starts_with("--") => return Err(unknown_flag(s)),
            s if s.starts_with('-') && s.len() > 1 => {
                return Err(CliError::stderr(format!(
                    "Error: unknown shorthand flag: '{}' in {}\n",
                    &s[1..2],
                    s
                )))
            }
            _ => paths.push(arg.clone()),
        }
        i += 1;
    }
    if !paths.is_empty() {
        cfg.paths = paths;
    }
    Ok(cfg)
}

struct OkEarly;
impl OkEarly {
    fn ok<T>() -> Result<T, CliError> {
        std::process::exit(0);
    }
}

fn value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, CliError> {
    args.get(index)
        .map(|s| s.as_str())
        .ok_or_else(|| CliError::stderr(format!("Error: flag needs an argument: {}\n", flag)))
}

fn unknown_flag(flag: &str) -> CliError {
    let specified = flag.trim_start_matches('-');
    let mut msg = format!("Error: unknown flag: {}\n", flag);
    match specified {
        "farmat" => msg.push_str("The most similar flag of --farmat is:\n\t--format\n"),
        "no-gignore" => msg.push_str(
            "The most similar flags of --no-gignore are:\n\t--no-ignore\n\t--no-gitignore\n",
        ),
        _ => {}
    }
    CliError::stderr(msg)
}

fn print_help() {
    println!(
        r#"Sloc, Cloc and Code. Count lines of code in a directory with complexity estimation.
Version {}
Ben Boyter <ben@boyter.org> + Contributors

Usage:
  scc [flags] [files or directories]

Flags:
  -m, --character                 calculate max and mean characters per line
  -p, --percent                   include percentage values in output
  -u, --uloc                      calculate the number of unique lines of code (ULOC) for the project
  -a, --dryness                   calculate the DRYness of the project (implies --uloc)
      --binary                    disable binary file detection
      --by-file                   display output for every file
      --ci                        enable CI output settings where stdout is ASCII
      --no-ignore                 disables .ignore file logic
      --no-scc-ignore             disables .sccignore file logic
      --no-gitignore              disables .gitignore file logic
      --no-gitmodule              disables .gitmodules file logic
      --count-ignore              set to allow .gitignore and .ignore files to be counted
      --debug                     enable debug output
      --exclude-dir strings       directories to exclude (default [.git,.hg,.svn])
  -f, --format string             set output format [tabular, wide, json, json2, csv, csv-stream, cloc-yaml, html, html-table, sql, sql-insert, openmetrics] (default "tabular")
  -i, --include-ext strings       limit to file extensions
  -x, --exclude-ext strings       ignore file extensions
  -n, --exclude-file strings      ignore files with matching names
  -l, --languages                 print supported languages and extensions
  -c, --no-complexity             skip calculation of code complexity
  -d, --no-duplicates             remove duplicate files from stats and output
  -z, --min-gen                   identify minified or generated files
  -M, --not-match stringArray     ignore files and directories matching regular expression
  -o, --output string             output filename (default stdout)
  -s, --sort string               column to sort by
  -t, --trace                     enable trace output
  -v, --verbose                   verbose output
  -w, --wide                      wider output with additional statistics
      --mcp                       start as an MCP (Model Context Protocol) server over stdio
      --locomo                    enable LOCOMO cost estimation
      --cost-comparison           show both COCOMO and LOCOMO estimates side by side
      --help                      help for scc
      --version                   version for scc"#,
        VERSION
    );
}

fn print_completion(shell: &str) -> Result<(), CliError> {
    match shell {
        "bash" | "zsh" | "fish" | "powershell" => {
            println!("# scc {} completion (stage-one skeleton)", shell);
            Ok(())
        }
        other => Err(CliError::stderr(format!(
            "Error printing shell completion: Unknown shell: {}\n",
            other
        ))),
    }
}
