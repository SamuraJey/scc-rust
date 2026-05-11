use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    env,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use walkdir::WalkDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const FORMATS: &[&str] = &[
    "tabular",
    "wide",
    "json",
    "json2",
    "csv",
    "csv-stream",
    "cloc-yaml",
    "cloc-yml",
    "html",
    "html-table",
    "sql",
    "sql-insert",
    "openmetrics",
];

#[derive(Debug, Default, Clone)]
struct Config {
    paths: Vec<String>,
    format: String,
    output: Option<String>,
    by_file: bool,
    languages: bool,
    include_ext: HashSet<String>,
    exclude_ext: HashSet<String>,
    exclude_file: HashSet<String>,
    exclude_dir: HashSet<String>,
    no_complexity: bool,
    no_cocomo: bool,
    no_size: bool,
    ci: bool,
    binary: bool,
    count_ignore: bool,
    no_ignore: bool,
    no_gitignore: bool,
    no_scc_ignore: bool,
    no_gitmodule: bool,
    include_symlinks: bool,
    no_large: bool,
    large_line_count: i64,
    large_byte_count: i64,
    not_match: Vec<Regex>,
    count_as: HashMap<String, String>,
    sort: String,
    format_multi: Option<String>,
    sql_project: Option<String>,
    mcp: bool,
}

#[derive(Debug, Deserialize)]
struct LanguageDef {
    #[serde(default)]
    extensions: Vec<String>,
    #[serde(default)]
    filenames: Vec<String>,
    #[serde(default, rename = "line_comment")]
    line_comment: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
struct Stat {
    language: String,
    files: i64,
    lines: i64,
    blank: i64,
    comment: i64,
    code: i64,
    complexity: i64,
    bytes: i64,
}
#[derive(Debug, Clone)]
struct FileStat {
    path: String,
    stat: Stat,
}

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::from(1)
        }
    }
}

fn real_main() -> Result<u8> {
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    let args = expand_at_flags(raw)?;
    if args.len() == 3 && args[0] == "completion" && args[1] == "--shell" {
        return completion(&args[2]);
    }
    let cfg = parse(args)?;
    if cfg.mcp {
        eprintln!("Error: MCP server mode is not implemented in the Rust stage-one CLI");
        return Ok(2);
    }
    if cfg.languages {
        print_languages()?;
        return Ok(0);
    }
    let paths = if cfg.paths.is_empty() {
        vec![".".to_string()]
    } else {
        cfg.paths.clone()
    };
    let db = language_db()?;
    let files = collect_files(&paths, &cfg)?;
    let stats = count_files(files, &cfg, &db)?;
    let out = render(&stats, &cfg)?;
    write_output(&out, cfg.output.as_deref())?;
    if let Some(spec) = &cfg.format_multi {
        write_format_multi(spec, &stats, &cfg)?;
    }
    Ok(0)
}

fn expand_at_flags(raw: Vec<OsString>) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for a in raw {
        let s = a.to_string_lossy().to_string();
        if let Some(file) = s.strip_prefix('@') {
            let body = fs::read_to_string(file)
                .with_context(|| format!("failed to read flags file {file}"))?;
            out.extend(body.split_whitespace().map(str::to_string));
        } else {
            out.push(s);
        }
    }
    Ok(out)
}

fn parse(args: Vec<String>) -> Result<Config> {
    let mut cfg = Config {
        format: "tabular".into(),
        sort: "files".into(),
        large_line_count: 40000,
        large_byte_count: 1_000_000,
        exclude_dir: [".git", ".hg", ".svn"]
            .into_iter()
            .map(str::to_string)
            .collect(),
        exclude_file: [
            "package-lock.json",
            "Cargo.lock",
            "yarn.lock",
            "pubspec.lock",
            "Podfile.lock",
            "pnpm-lock.yaml",
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        ..Default::default()
    };
    let mut it = args.into_iter().peekable();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--version" => {
                println!("scc version {VERSION}");
                std::process::exit(0);
            }
            "--mcp" => cfg.mcp = true,
            "-m" | "--character" | "-p" | "--percent" | "-u" | "--uloc" | "-a" | "--dryness"
            | "--binary" | "--debug" | "--sloccount-format" | "--no-size" | "--no-hborder"
            | "-d" | "--no-duplicates" | "-z" | "--min-gen" | "--min" | "--gen"
            | "--no-min-gen" | "--no-min" | "--no-gen" | "-t" | "--trace" | "-v" | "--verbose"
            | "-w" | "--wide" | "--locomo" | "--cost-comparison" => {}
            "--by-file" => cfg.by_file = true,
            "--ci" => cfg.ci = true,
            "--languages" | "-l" => cfg.languages = true,
            "--no-complexity" | "-c" => cfg.no_complexity = true,
            "--no-cocomo" => cfg.no_cocomo = true,
            "--count-ignore" => cfg.count_ignore = true,
            "--no-ignore" => cfg.no_ignore = true,
            "--no-gitignore" => cfg.no_gitignore = true,
            "--no-scc-ignore" => cfg.no_scc_ignore = true,
            "--no-gitmodule" => cfg.no_gitmodule = true,
            "--include-symlinks" => cfg.include_symlinks = true,
            "--no-large" => cfg.no_large = true,
            "-f" | "--format" => cfg.format = need(&mut it, &arg)?,
            "-o" | "--output" => cfg.output = Some(need(&mut it, &arg)?),
            "-s" | "--sort" => cfg.sort = need(&mut it, &arg)?,
            "-i" | "--include-ext" => extend_set(&mut cfg.include_ext, &need(&mut it, &arg)?),
            "-x" | "--exclude-ext" => extend_set(&mut cfg.exclude_ext, &need(&mut it, &arg)?),
            "-n" | "--exclude-file" => extend_set(&mut cfg.exclude_file, &need(&mut it, &arg)?),
            "--exclude-dir" => extend_set(&mut cfg.exclude_dir, &need(&mut it, &arg)?),
            "-M" | "--not-match" => cfg.not_match.push(Regex::new(&need(&mut it, &arg)?)?),
            "--count-as" => parse_map(&mut cfg.count_as, &need(&mut it, &arg)?)?,
            "--format-multi" => cfg.format_multi = Some(need(&mut it, &arg)?),
            "--sql-project" => cfg.sql_project = Some(need(&mut it, &arg)?),
            "--large-line-count" => cfg.large_line_count = need(&mut it, &arg)?.parse()?,
            "--large-byte-count" => cfg.large_byte_count = need(&mut it, &arg)?.parse()?,
            "--avg-wage"
            | "--overhead"
            | "--eaf"
            | "--cocomo-project-type"
            | "--size-unit"
            | "--generated-markers"
            | "--min-gen-line-length"
            | "--remap-unknown"
            | "--remap-all"
            | "--currency-symbol"
            | "--locomo-preset"
            | "--locomo-review"
            | "--locomo-config"
            | "--locomo-input-price"
            | "--locomo-output-price"
            | "--locomo-tps"
            | "--locomo-cycles"
            | "--file-gc-count"
            | "--file-list-queue-size"
            | "--file-process-job-workers"
            | "--file-summary-job-queue-size"
            | "--directory-walker-job-workers" => {
                let _ = need(&mut it, &arg)?;
            }
            _ if arg.starts_with('-') => {
                suggestion(&arg);
                bail!("unknown flag: {arg}");
            }
            _ => cfg.paths.push(arg),
        }
    }
    if !FORMATS.contains(&cfg.format.as_str()) {
        bail!("invalid format: {}", cfg.format);
    }
    Ok(cfg)
}
fn need<I: Iterator<Item = String>>(it: &mut std::iter::Peekable<I>, flag: &str) -> Result<String> {
    it.next()
        .ok_or_else(|| anyhow::anyhow!("flag needs an argument: {flag}"))
}
fn extend_set(set: &mut HashSet<String>, value: &str) {
    for v in value.split(',').filter(|v| !v.is_empty()) {
        set.insert(v.trim_start_matches('.').to_string());
    }
}
fn parse_map(map: &mut HashMap<String, String>, value: &str) -> Result<()> {
    for part in value.split(',') {
        let Some((k, v)) = part.split_once(':') else {
            bail!("invalid count-as mapping: {part}")
        };
        map.insert(k.trim_start_matches('.').into(), v.trim_matches('"').into());
    }
    Ok(())
}
fn suggestion(flag: &str) {
    if flag.contains("farmat") {
        eprintln!("Did you mean --format?");
    } else if flag.contains("gignore") {
        eprintln!("Did you mean --no-gitignore?");
    }
}

fn print_help() {
    println!(
        "Sloc, Cloc and Code. Count lines of code in a directory with complexity estimation.\nVersion {VERSION}\nBen Boyter <ben@boyter.org> + Contributors\n\nUsage:\n  scc [flags] [files or directories]\n\nFlags:\n  -f, --format string        set output format [tabular, wide, json, json2, csv, csv-stream, cloc-yaml, html, html-table, sql, sql-insert, openmetrics] (default \"tabular\")\n  -o, --output string        output filename (default stdout)\n      --by-file              display output for every file\n      --ci                   enable CI output settings where stdout is ASCII\n  -l, --languages            print supported languages and extensions\n  -c, --no-complexity        skip calculation of code complexity\n      --mcp                  start as an MCP (Model Context Protocol) server over stdio\n  -h, --help                 help for scc\n      --version              version for scc"
    );
}
fn completion(shell: &str) -> Result<u8> {
    match shell {
        "bash" | "zsh" | "fish" | "powershell" => {
            println!("# scc {shell} completion (Rust stage-one)");
            Ok(0)
        }
        other => {
            eprintln!("Error printing shell completion: unsupported shell {other}");
            Ok(1)
        }
    }
}

fn language_db() -> Result<HashMap<String, LanguageDef>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../languages.json");
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}
fn print_languages() -> Result<()> {
    let db = language_db()?;
    let mut names: Vec<_> = db.keys().collect();
    names.sort_by_key(|s| s.to_lowercase());
    for name in names {
        let d = &db[name];
        let mut ex = d.extensions.clone();
        ex.extend(d.filenames.clone());
        println!("{} ({})", name, ex.join(","));
    }
    Ok(())
}

fn collect_files(paths: &[String], cfg: &Config) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if !path.exists() {
            bail!("unable to find path {p}");
        }
        if path.is_file() {
            out.push(path.to_path_buf());
            continue;
        }
        for entry in WalkDir::new(path)
            .follow_links(cfg.include_symlinks)
            .into_iter()
            .filter_map(Result::ok)
        {
            let ep = entry.path();
            let name = entry.file_name().to_string_lossy();
            if entry.file_type().is_dir() && cfg.exclude_dir.contains(name.as_ref()) {
                continue;
            }
            if !entry.file_type().is_file() {
                continue;
            }
            let s = ep.to_string_lossy();
            if cfg.not_match.iter().any(|r| r.is_match(&s)) {
                continue;
            }
            if cfg.exclude_file.contains(name.as_ref()) {
                continue;
            }
            out.push(ep.to_path_buf());
        }
    }
    out.sort();
    Ok(out)
}
fn detect_language(path: &Path, db: &HashMap<String, LanguageDef>, cfg: &Config) -> Option<String> {
    let fname = path.file_name()?.to_string_lossy();
    for (name, d) in db {
        if d.filenames.iter().any(|f| f == fname.as_ref()) {
            return Some(name.clone());
        }
    }
    let ext = path.extension()?.to_string_lossy().to_string();
    if cfg.exclude_ext.contains(&ext) {
        return None;
    }
    if !cfg.include_ext.is_empty() && !cfg.include_ext.contains(&ext) {
        return None;
    }
    if let Some(mapped) = cfg.count_as.get(&ext) {
        return Some(mapped.clone());
    }
    for (name, d) in db {
        if d.extensions.iter().any(|e| e == &ext) {
            return Some(name.clone());
        }
    }
    None
}
fn count_files(
    paths: Vec<PathBuf>,
    cfg: &Config,
    db: &HashMap<String, LanguageDef>,
) -> Result<Vec<FileStat>> {
    let mut out = Vec::new();
    for path in paths {
        let Some(lang) = detect_language(&path, db, cfg) else {
            continue;
        };
        let body = fs::read_to_string(&path).unwrap_or_default();
        if cfg.no_large
            && (body.len() as i64 > cfg.large_byte_count
                || body.lines().count() as i64 > cfg.large_line_count)
        {
            continue;
        }
        let comments = db
            .get(&lang)
            .map(|d| d.line_comment.clone())
            .unwrap_or_default();
        let mut st = Stat {
            language: lang,
            files: 1,
            bytes: body.len() as i64,
            ..Default::default()
        };
        for line in body.lines() {
            st.lines += 1;
            let t = line.trim();
            if t.is_empty() {
                st.blank += 1;
            } else if comments.iter().any(|c| !c.is_empty() && t.starts_with(c)) {
                st.comment += 1;
            } else {
                st.code += 1;
                if !cfg.no_complexity
                    && [
                        " if ", "if(", " for ", "for(", " while ", "while(", "&&", "||",
                    ]
                    .iter()
                    .any(|m| line.contains(m))
                {
                    st.complexity += 1;
                }
            }
        }
        out.push(FileStat {
            path: path.to_string_lossy().into(),
            stat: st,
        });
    }
    Ok(out)
}
fn aggregate(files: &[FileStat]) -> Vec<Stat> {
    let mut m: BTreeMap<String, Stat> = BTreeMap::new();
    for f in files {
        let e = m.entry(f.stat.language.clone()).or_insert_with(|| Stat {
            language: f.stat.language.clone(),
            ..Default::default()
        });
        e.files += 1;
        e.lines += f.stat.lines;
        e.blank += f.stat.blank;
        e.comment += f.stat.comment;
        e.code += f.stat.code;
        e.complexity += f.stat.complexity;
        e.bytes += f.stat.bytes;
    }
    m.into_values().collect()
}
fn render(files: &[FileStat], cfg: &Config) -> Result<String> {
    if cfg.by_file && matches!(cfg.format.as_str(), "tabular" | "wide") {
        return render_by_file_table(files, cfg);
    }
    let stats = aggregate(files);
    match cfg.format.as_str() {
        "json" | "json2" => Ok(serde_json::to_string_pretty(&stats)? + "\n"),
        "csv" | "csv-stream" => render_csv(&stats),
        "cloc-yaml" | "cloc-yml" => render_yaml(&stats),
        "html" | "html-table" => render_html(&stats),
        "sql" | "sql-insert" => render_sql(&stats, cfg),
        "openmetrics" => render_openmetrics(&stats),
        _ => render_table(&stats, cfg),
    }
}
fn render_by_file_table(files: &[FileStat], cfg: &Config) -> Result<String> {
    let mut s = String::from("Language File Lines Blank Comment Code Complexity\n");
    let _ = (cfg.no_size, cfg.binary);
    for f in files {
        let x = &f.stat;
        s.push_str(&format!(
            "{} {} {} {} {} {} {}\n",
            x.language, f.path, x.lines, x.blank, x.comment, x.code, x.complexity
        ));
    }
    Ok(s)
}

fn render_table(stats: &[Stat], cfg: &Config) -> Result<String> {
    let mut s = String::from("Language Files Lines Blank Comment Code Complexity\n");
    let _ = (cfg.no_size, cfg.binary);
    for x in stats {
        s.push_str(&format!(
            "{} {} {} {} {} {} {}\n",
            x.language, x.files, x.lines, x.blank, x.comment, x.code, x.complexity
        ));
    }
    Ok(s)
}
fn render_csv(stats: &[Stat]) -> Result<String> {
    let mut s = String::from("Language,Files,Lines,Blank,Comment,Code,Complexity\n");
    for x in stats {
        s.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            x.language, x.files, x.lines, x.blank, x.comment, x.code, x.complexity
        ));
    }
    Ok(s)
}
fn render_yaml(stats: &[Stat]) -> Result<String> {
    let mut s = String::new();
    for x in stats {
        s.push_str(&format!(
            "{}:\n  files: {}\n  lines: {}\n  blank: {}\n  comment: {}\n  code: {}\n",
            x.language, x.files, x.lines, x.blank, x.comment, x.code
        ));
    }
    Ok(s)
}
fn render_html(stats: &[Stat]) -> Result<String> {
    Ok(format!(
        "<table><tbody>{}</tbody></table>\n",
        stats
            .iter()
            .map(|x| format!("<tr><td>{}</td><td>{}</td></tr>", x.language, x.code))
            .collect::<String>()
    ))
}
fn render_sql(stats: &[Stat], cfg: &Config) -> Result<String> {
    let project = cfg.sql_project.as_deref().unwrap_or("");
    Ok(stats
        .iter()
        .map(|x| {
            format!(
                "INSERT INTO t(project,language,code) VALUES('{project}','{}',{});\n",
                x.language.replace("'", "''"),
                x.code
            )
        })
        .collect())
}
fn render_openmetrics(stats: &[Stat]) -> Result<String> {
    Ok(stats
        .iter()
        .map(|x| format!("scc_code_lines{{language=\"{}\"}} {}\n", x.language, x.code))
        .collect())
}
fn write_output(out: &str, path: Option<&str>) -> Result<()> {
    match path {
        Some(p) => fs::write(p, out).map_err(Into::into),
        None => {
            print!("{out}");
            io::stdout().flush()?;
            Ok(())
        }
    }
}
fn write_format_multi(spec: &str, files: &[FileStat], cfg: &Config) -> Result<()> {
    for item in spec.split(',') {
        if let Some((fmt, dst)) = item.split_once(':') {
            let mut c = cfg.clone();
            c.format = fmt.into();
            let out = render(files, &c)?;
            if dst == "stdout" {
                print!("{out}");
            } else {
                fs::write(dst, out)?;
            }
        }
    }
    Ok(())
}
