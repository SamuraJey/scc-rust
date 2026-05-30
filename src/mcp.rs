use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::engine;
use crate::format;
use crate::model::FileStats;

const JSONRPC_VERSION: &str = "2.0";
const LATEST_PROTOCOL_VERSION: &str = "2025-11-25";
const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";
const VALID_PROTOCOL_VERSIONS: &[&str] = &[
    LATEST_PROTOCOL_VERSION,
    "2025-06-18",
    DEFAULT_PROTOCOL_VERSION,
    "2024-11-05",
];

const ANALYZE_DESCRIPTION: &str = "Count lines of code, comments, blanks and estimate complexity for a project directory or file. Supports 200+ languages.\n\nReturns per-language summary with:\n- files: number of source files\n- lines: total lines\n- code: lines of actual code\n- comment: lines of comments\n- blank: blank lines\n- complexity: estimated cyclomatic complexity\n- bytes: total size in bytes\n\nAlso returns COCOMO cost/schedule estimates and optionally LOCOMO (LLM cost) estimates.\n\nUse by_file with sort=complexity to find the most complex files in a project.";

const PATH_DESCRIPTION: &str = "Directory or file path to analyze. Defaults to current directory.";
const SORT_DESCRIPTION: &str = "Column to sort results by: files, name, lines, blank, code, comment, complexity, bytes. Default: files.";
const BY_FILE_DESCRIPTION: &str = "If true, return per-file results instead of per-language summary. Useful with sort to find e.g. the most complex or largest files. Use with limit to control response size.";
const LIMIT_DESCRIPTION: &str =
    "Maximum number of files to return per language when by_file is true. Defaults to 10. Set to -1 for unlimited.";
const INCLUDE_EXT_DESCRIPTION: &str =
    "Comma-separated list of file extensions to include (e.g. 'go,java,js').";
const EXCLUDE_EXT_DESCRIPTION: &str =
    "Comma-separated list of file extensions to exclude (e.g. 'json,xml').";
const NO_DUPLICATES_DESCRIPTION: &str = "Remove duplicate files from stats.";
const NO_MIN_GEN_DESCRIPTION: &str = "Exclude minified or generated files.";
const LOCOMO_DESCRIPTION: &str =
    "Include LOCOMO (LLM Output COst MOdel) cost estimation in results.";
const LOCOMO_PRESET_DESCRIPTION: &str = "LOCOMO model preset: large (GPT-4/Opus class), medium (Sonnet class), small (Haiku class), local (local LLM). Default: medium.";

pub(crate) fn serve(version: &str) -> i32 {
    match serve_stdio(version) {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("scc-mcp: server error: {err}");
            1
        }
    }
}

fn serve_stdio(version: &str) -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if let Some(response) = handle_line(&line, version) {
            stdout.write_all(response.as_bytes())?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

fn handle_line(line: &str, version: &str) -> Option<String> {
    let value = match serde_json::from_str::<Value>(line) {
        Ok(value) => value,
        Err(_) => return Some(rpc_error(Value::Null, -32700, "Parse error")),
    };
    let id = value.get("id").cloned()?;
    if value.get("jsonrpc").and_then(Value::as_str) != Some(JSONRPC_VERSION) {
        return Some(rpc_error(id, -32600, "Invalid JSON-RPC version"));
    }
    let method = value
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match method {
        "initialize" => Some(rpc_success(
            id,
            initialize_result(protocol_version(&value), version),
        )),
        "ping" => Some(rpc_success(id, EmptyObject {})),
        "tools/list" => Some(rpc_success(id, tools_list_result())),
        "tools/call" => Some(handle_tool_call(id, &value)),
        "resources/list" | "resources/templates/list" | "resources/read" => {
            Some(rpc_error(id, -32601, "resources not supported"))
        }
        "prompts/list" | "prompts/get" => Some(rpc_error(id, -32601, "prompts not supported")),
        "" => Some(rpc_error(id, -32600, "Invalid request")),
        other => Some(rpc_error(id, -32601, format!("Method {other} not found"))),
    }
}

fn protocol_version(value: &Value) -> String {
    let requested = value
        .pointer("/params/protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROTOCOL_VERSION);
    if VALID_PROTOCOL_VERSIONS.contains(&requested) {
        requested.to_string()
    } else {
        LATEST_PROTOCOL_VERSION.to_string()
    }
}

fn handle_tool_call(id: Value, value: &Value) -> String {
    let name = value
        .pointer("/params/name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if name != "analyze" {
        return rpc_error(
            id,
            -32602,
            format!("tool '{name}' not found: tool not found"),
        );
    }
    let arguments = value
        .pointer("/params/arguments")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    rpc_success(id, analyze_tool(&arguments))
}

fn initialize_result(protocol_version: String, version: &str) -> InitializeResult<'_> {
    InitializeResult {
        protocol_version,
        capabilities: ServerCapabilities {
            tools: EmptyObject {},
        },
        server_info: Implementation {
            name: "scc",
            version,
        },
    }
}

fn tools_list_result() -> ToolsListResult {
    ToolsListResult {
        tools: vec![Tool {
            annotations: ToolAnnotations {
                read_only_hint: false,
                destructive_hint: true,
                idempotent_hint: false,
                open_world_hint: true,
            },
            description: ANALYZE_DESCRIPTION,
            input_schema: analyze_input_schema(),
            name: "analyze",
        }],
    }
}

fn analyze_input_schema() -> Value {
    json!({
        "properties": {
            "by_file": {
                "description": BY_FILE_DESCRIPTION,
                "type": "boolean",
            },
            "exclude_ext": {
                "description": EXCLUDE_EXT_DESCRIPTION,
                "type": "string",
            },
            "include_ext": {
                "description": INCLUDE_EXT_DESCRIPTION,
                "type": "string",
            },
            "limit": {
                "description": LIMIT_DESCRIPTION,
                "type": "number",
            },
            "locomo": {
                "description": LOCOMO_DESCRIPTION,
                "type": "boolean",
            },
            "locomo_preset": {
                "description": LOCOMO_PRESET_DESCRIPTION,
                "type": "string",
            },
            "no_duplicates": {
                "description": NO_DUPLICATES_DESCRIPTION,
                "type": "boolean",
            },
            "no_min_gen": {
                "description": NO_MIN_GEN_DESCRIPTION,
                "type": "boolean",
            },
            "path": {
                "description": PATH_DESCRIPTION,
                "type": "string",
            },
            "sort": {
                "description": SORT_DESCRIPTION,
                "type": "string",
            },
        },
        "required": [],
        "type": "object",
    })
}

fn analyze_tool(args: &Map<String, Value>) -> ToolCallResult {
    match analyze_tool_inner(args) {
        Ok(text) => ToolCallResult::text(text),
        Err(err) => ToolCallResult::error(err),
    }
}

fn analyze_tool_inner(args: &Map<String, Value>) -> Result<String, String> {
    let path = args.get("path").and_then(Value::as_str).unwrap_or(".");
    let abs_path = absolute_clean(path).map_err(|err| format!("invalid path: {err}"))?;
    if let Err(err) = std::fs::metadata(&abs_path) {
        return Err(format!(
            "path cannot be accessed: {}: {}",
            display_path(&abs_path),
            go_style_stat_error(&abs_path, &err)
        ));
    }

    let sort = args
        .get("sort")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("files");
    let by_file = args
        .get("by_file")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let file_limit = match args.get("limit").and_then(Value::as_f64) {
        Some(value) if value < 0.0 => 0,
        Some(value) => value as usize,
        None => 10,
    };

    let mut engine_args = vec![
        "--sort".to_string(),
        sort.to_string(),
        display_path(&abs_path).to_string(),
    ];
    if by_file {
        engine_args.insert(0, "--by-file".to_string());
    }
    if let Some(include_ext) = args
        .get("include_ext")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        engine_args.insert(0, include_ext.to_string());
        engine_args.insert(0, "--include-ext".to_string());
    }
    if let Some(exclude_ext) = args
        .get("exclude_ext")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        engine_args.insert(0, exclude_ext.to_string());
        engine_args.insert(0, "--exclude-ext".to_string());
    }
    if args
        .get("no_duplicates")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        engine_args.insert(0, "--no-duplicates".to_string());
    }
    if args
        .get("no_min_gen")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        engine_args.insert(0, "--no-min-gen".to_string());
    }
    if args.get("locomo").and_then(Value::as_bool).unwrap_or(false) {
        engine_args.insert(0, "--locomo".to_string());
    }
    if let Some(preset) = args
        .get("locomo_preset")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        engine_args.insert(0, preset.to_string());
        engine_args.insert(0, "--locomo-preset".to_string());
    }

    let analysis =
        engine::analyze(&engine_args).map_err(|err| format!("analysis failed: {err}"))?;
    let response = McpAnalyzeResponse::new(
        display_path(&abs_path).to_string(),
        &analysis.stats,
        &analysis.sort_by,
        by_file,
        file_limit,
        &analysis.options,
    );
    serde_json::to_string_pretty(&response)
        .map_err(|err| format!("failed to serialize results: {err}"))
}

fn absolute_clean(path: &str) -> io::Result<PathBuf> {
    let path = Path::new(path);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    Ok(clean_path(&absolute))
}

fn clean_path(path: &Path) -> PathBuf {
    let mut cleaned = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => cleaned.push(prefix.as_os_str()),
            Component::RootDir => cleaned.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                cleaned.pop();
            }
            Component::Normal(part) => cleaned.push(part),
        }
    }
    cleaned
}

fn display_path(path: &Path) -> String {
    path.display().to_string()
}

fn go_style_stat_error(path: &Path, err: &io::Error) -> String {
    let reason = match err.kind() {
        io::ErrorKind::NotFound => "no such file or directory".to_string(),
        io::ErrorKind::PermissionDenied => "permission denied".to_string(),
        _ => err.to_string(),
    };
    format!("stat {}: {reason}", display_path(path))
}

#[derive(Debug, Clone, Default)]
struct Total {
    name: String,
    files: usize,
    lines: usize,
    code: usize,
    comment: usize,
    blank: usize,
    complexity: usize,
    bytes: usize,
}

#[derive(Debug, Serialize)]
struct McpAnalyzeResponse {
    path: String,
    languages: Vec<McpLanguageResult>,
    totals: McpTotals,
    cocomo: McpCocomo,
    #[serde(skip_serializing_if = "Option::is_none")]
    locomo: Option<McpLocomo>,
    #[serde(rename = "totalFiles")]
    file_count: usize,
    #[serde(rename = "totalLines")]
    total_lines: usize,
    #[serde(rename = "totalCode")]
    total_code: usize,
}

impl McpAnalyzeResponse {
    fn new(
        path: String,
        files: &[FileStats],
        sort_by: &str,
        by_file: bool,
        file_limit: usize,
        options: &format::RenderOptions,
    ) -> Self {
        let totals_by_language = sorted_totals(files, sort_by);
        let mut totals = McpTotals::default();
        let mut languages = Vec::with_capacity(totals_by_language.len());

        for total in totals_by_language {
            totals.files += total.files;
            totals.lines += total.lines;
            totals.code += total.code;
            totals.comment += total.comment;
            totals.blank += total.blank;
            totals.complexity += total.complexity;
            totals.bytes += total.bytes;

            let mut language = McpLanguageResult {
                name: total.name.clone(),
                files: total.files,
                lines: total.lines,
                code: total.code,
                comment: total.comment,
                blank: total.blank,
                complexity: total.complexity,
                bytes: total.bytes,
                file_list: Vec::new(),
            };
            if by_file {
                let mut language_files = files
                    .iter()
                    .filter(|file| file.language == total.name)
                    .collect::<Vec<_>>();
                sort_files(&mut language_files, sort_by);
                if file_limit > 0 && language_files.len() > file_limit {
                    language_files.truncate(file_limit);
                }
                language.file_list = language_files
                    .into_iter()
                    .map(McpFileResult::from_file)
                    .collect();
            }
            languages.push(language);
        }

        let estimates = format::cocomo_estimates(totals.code, options);
        let locomo = options.locomo.then(|| {
            let result = format::locomo_estimate(totals.code, totals.complexity, options);
            McpLocomo {
                cost: result.cost,
                input_tokens: result.input_tokens,
                output_tokens: result.output_tokens,
                generation_seconds: result.generation_seconds,
                review_hours: result.review_hours,
                preset: result.preset,
                average_complexity_mult: result.average_complexity_multiplier,
                cycles: result.iteration_factor,
            }
        });

        Self {
            path,
            languages,
            totals: totals.clone(),
            cocomo: McpCocomo {
                estimated_cost: estimates.cost,
                estimated_schedule_months: estimates.schedule,
                estimated_people: estimates.people,
            },
            locomo,
            file_count: totals.files,
            total_lines: totals.lines,
            total_code: totals.code,
        }
    }
}

#[derive(Debug, Serialize)]
struct McpLanguageResult {
    name: String,
    files: usize,
    lines: usize,
    code: usize,
    comment: usize,
    blank: usize,
    complexity: usize,
    bytes: usize,
    #[serde(rename = "fileList", skip_serializing_if = "Vec::is_empty")]
    file_list: Vec<McpFileResult>,
}

#[derive(Debug, Serialize)]
struct McpFileResult {
    location: String,
    filename: String,
    language: String,
    lines: usize,
    code: usize,
    comment: usize,
    blank: usize,
    complexity: usize,
    bytes: usize,
}

impl McpFileResult {
    fn from_file(file: &FileStats) -> Self {
        Self {
            location: file.path.clone(),
            filename: Path::new(&file.path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&file.path)
                .to_string(),
            language: file.language.clone(),
            lines: file.lines,
            code: file.code,
            comment: file.comments,
            blank: file.blanks,
            complexity: file.complexity,
            bytes: file.bytes,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
struct McpTotals {
    files: usize,
    lines: usize,
    code: usize,
    comment: usize,
    blank: usize,
    complexity: usize,
    bytes: usize,
}

#[derive(Debug, Serialize)]
struct McpCocomo {
    #[serde(rename = "estimatedCost")]
    estimated_cost: f64,
    #[serde(rename = "estimatedScheduleMonths")]
    estimated_schedule_months: f64,
    #[serde(rename = "estimatedPeople")]
    estimated_people: f64,
}

#[derive(Debug, Serialize)]
struct McpLocomo {
    cost: f64,
    #[serde(rename = "inputTokens")]
    input_tokens: f64,
    #[serde(rename = "outputTokens")]
    output_tokens: f64,
    #[serde(rename = "generationSeconds")]
    generation_seconds: f64,
    #[serde(rename = "reviewHours")]
    review_hours: f64,
    preset: String,
    #[serde(rename = "averageComplexityMultiplier")]
    average_complexity_mult: f64,
    cycles: f64,
}

fn sorted_totals(files: &[FileStats], sort_by: &str) -> Vec<Total> {
    let mut map = BTreeMap::<String, Total>::new();
    for file in files {
        let total = map.entry(file.language.clone()).or_insert_with(|| Total {
            name: file.language.clone(),
            ..Total::default()
        });
        total.files += 1;
        total.lines += file.lines;
        total.code += file.code;
        total.comment += file.comments;
        total.blank += file.blanks;
        total.complexity += file.complexity;
        total.bytes += file.bytes;
    }
    let mut totals = map.into_values().collect::<Vec<_>>();
    totals.sort_by(|a, b| {
        let tie = || a.name.cmp(&b.name);
        match sort_by {
            "name" | "names" | "language" | "languages" | "lang" | "langs" => tie(),
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(tie),
            "blank" | "blanks" => b.blank.cmp(&a.blank).then_with(tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(tie),
            "comment" | "comments" => b.comment.cmp(&a.comment).then_with(tie),
            "complexity" | "complexitys" | "comp" => b.complexity.cmp(&a.complexity).then_with(tie),
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(tie),
            "file" | "files" | "" => b.files.cmp(&a.files).then_with(tie),
            _ => b.files.cmp(&a.files).then_with(tie),
        }
    });
    totals
}

fn sort_files(files: &mut [&FileStats], sort_by: &str) {
    files.sort_by(|a, b| {
        let tie = || a.path.cmp(&b.path);
        match sort_by {
            "name" | "names" | "language" | "languages" | "lang" | "langs" => {
                file_name(&a.path).cmp(file_name(&b.path)).then_with(tie)
            }
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(tie),
            "blank" | "blanks" => b.blanks.cmp(&a.blanks).then_with(tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(tie),
            "comment" | "comments" => b.comments.cmp(&a.comments).then_with(tie),
            "complexity" | "complexitys" | "comp" => b.complexity.cmp(&a.complexity).then_with(tie),
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(tie),
            _ => b.lines.cmp(&a.lines).then_with(tie),
        }
    });
}

fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

fn rpc_success<T: Serialize>(id: Value, result: T) -> String {
    serde_json::to_string(&RpcSuccess {
        jsonrpc: JSONRPC_VERSION,
        id,
        result,
    })
    .expect("serialize JSON-RPC success")
}

fn rpc_error(id: Value, code: i64, message: impl Into<String>) -> String {
    serde_json::to_string(&RpcError {
        jsonrpc: JSONRPC_VERSION,
        id,
        error: RpcErrorDetails {
            code,
            message: message.into(),
        },
    })
    .expect("serialize JSON-RPC error")
}

#[derive(Debug, Serialize)]
struct RpcSuccess<T: Serialize> {
    jsonrpc: &'static str,
    id: Value,
    result: T,
}

#[derive(Debug, Serialize)]
struct RpcError {
    jsonrpc: &'static str,
    id: Value,
    error: RpcErrorDetails,
}

#[derive(Debug, Serialize)]
struct RpcErrorDetails {
    code: i64,
    message: String,
}

#[derive(Debug, Serialize)]
struct EmptyObject {}

#[derive(Debug, Serialize)]
struct InitializeResult<'a> {
    #[serde(rename = "protocolVersion")]
    protocol_version: String,
    capabilities: ServerCapabilities,
    #[serde(rename = "serverInfo")]
    server_info: Implementation<'a>,
}

#[derive(Debug, Serialize)]
struct ServerCapabilities {
    tools: EmptyObject,
}

#[derive(Debug, Serialize)]
struct Implementation<'a> {
    name: &'a str,
    version: &'a str,
}

#[derive(Debug, Serialize)]
struct ToolsListResult {
    tools: Vec<Tool>,
}

#[derive(Debug, Serialize)]
struct Tool {
    annotations: ToolAnnotations,
    description: &'static str,
    #[serde(rename = "inputSchema")]
    input_schema: Value,
    name: &'static str,
}

#[derive(Debug, Serialize)]
struct ToolAnnotations {
    #[serde(rename = "readOnlyHint")]
    read_only_hint: bool,
    #[serde(rename = "destructiveHint")]
    destructive_hint: bool,
    #[serde(rename = "idempotentHint")]
    idempotent_hint: bool,
    #[serde(rename = "openWorldHint")]
    open_world_hint: bool,
}

#[derive(Debug, Serialize)]
struct ToolCallResult {
    content: Vec<TextContent>,
    #[serde(rename = "isError", skip_serializing_if = "is_false")]
    is_error: bool,
}

impl ToolCallResult {
    fn text(text: String) -> Self {
        Self {
            content: vec![TextContent { kind: "text", text }],
            is_error: false,
        }
    }

    fn error(text: String) -> Self {
        Self {
            content: vec![TextContent { kind: "text", text }],
            is_error: true,
        }
    }
}

#[derive(Debug, Serialize)]
struct TextContent {
    #[serde(rename = "type")]
    kind: &'static str,
    text: String,
}

fn is_false(value: &bool) -> bool {
    !*value
}
