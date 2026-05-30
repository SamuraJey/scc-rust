use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

fn run_mcp(messages: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scc"))
        .arg("--mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp server");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for message in messages {
            writeln!(stdin, "{}", serde_json::to_string(message).unwrap()).unwrap();
        }
    }
    let output = child.wait_with_output().expect("mcp output");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn mcp_initialize_and_tools_list_match_original_shape() {
    let responses = run_mcp(&[
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "0.1"}
            }
        }),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    ]);

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["id"], 1);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(responses[0]["result"]["capabilities"]["tools"], json!({}));
    assert_eq!(responses[0]["result"]["serverInfo"]["name"], "scc");

    let tool = &responses[1]["result"]["tools"][0];
    assert_eq!(tool["name"], "analyze");
    assert_eq!(tool["inputSchema"]["type"], "object");
    assert!(tool["inputSchema"]["properties"]["path"]["description"]
        .as_str()
        .unwrap()
        .contains("Defaults to current directory"));
}

#[test]
fn mcp_analyze_returns_scc_summary_json_as_text_content() {
    let dir = std::env::temp_dir().join(format!("scc-rust-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("main.rs"),
        "fn main() {\n    println!(\"hi\");\n}\n",
    )
    .unwrap();
    std::fs::write(dir.join("app.js"), "// comment\nconst x = 1;\n\n").unwrap();

    let responses = run_mcp(&[
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {"protocolVersion": "2025-03-26", "capabilities": {}}
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "analyze",
                "arguments": {
                    "path": dir,
                    "by_file": true,
                    "sort": "lines",
                    "limit": 1,
                    "locomo": true,
                    "locomo_preset": "small"
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "analyze",
                "arguments": {"path": dir.join("missing")}
            }
        }),
    ]);

    let success = responses.iter().find(|value| value["id"] == 2).unwrap();
    let text = success["result"]["content"][0]["text"].as_str().unwrap();
    let payload: Value = serde_json::from_str(text).unwrap();
    assert_eq!(payload["path"], dir.to_string_lossy().to_string());
    assert_eq!(payload["totals"]["files"], 2);
    assert_eq!(payload["totals"]["lines"], 6);
    assert_eq!(payload["totalFiles"], 2);
    assert!(payload["cocomo"]["estimatedCost"].as_f64().unwrap() > 0.0);
    assert_eq!(payload["locomo"]["preset"], "small");
    assert!(payload["languages"]
        .as_array()
        .unwrap()
        .iter()
        .any(|language| language["fileList"][0]["location"]
            .as_str()
            .unwrap()
            .ends_with("main.rs")));

    let missing = responses.iter().find(|value| value["id"] == 3).unwrap();
    assert_eq!(missing["result"]["isError"], true);
    assert!(missing["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("path cannot be accessed"));
}
