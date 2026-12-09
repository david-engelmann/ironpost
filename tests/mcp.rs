#[allow(dead_code)]
mod common;

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use ironpost::{handle_mcp_line, serve_stdio, strict_parse, Value, MAX_MCP_LINE_BYTES};

fn root() -> PathBuf {
    common::root()
}

fn temp_dir(tag: &str) -> PathBuf {
    common::temp_dir_with("ironpost-mcp-test", tag)
}

#[test]
fn mcp_handshake_tools_and_error_paths_work_end_to_end() {
    let dir = temp_dir("mcp-stdio");
    let log_path = dir.join("audit.jsonl");
    let starter_raw =
        std::fs::read_to_string(root().join("examples/policies/coding_agent_policy.json")).unwrap();
    let starter =
        String::from_utf8(ironpost::canonical(&strict_parse(&starter_raw).unwrap())).unwrap();
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}"#;
    let notify = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let list = r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#;
    let validate = format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"validate_policy","arguments":{{"policy":{starter}}}}}}}"#
    );
    let explain = format!(
        r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"explain_call","arguments":{{"policy":{starter},"call":{{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}},"at":"2031-05-04T12:00:00+00:00"}}}}}}"#
    );
    let check = format!(
        r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"check_call","arguments":{{"policy":{starter},"call":{{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/src/lib.rs"}},"log_path":{},"at":"2031-05-04T12:00:00+00:00"}}}}}}"#,
        serde_escape(&log_path.display().to_string())
    );
    let verify = format!(
        r#"{{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{{"name":"verify_log","arguments":{{"log_path":{}}}}}}}"#,
        serde_escape(&log_path.display().to_string())
    );
    let audit = format!(
        r#"{{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{{"name":"audit_log","arguments":{{"log_path":{},"sample":2}}}}}}"#,
        serde_escape(&log_path.display().to_string())
    );
    let unknown_tool = r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"run_shell","arguments":{}}}"#;

    let input = format!(
        "{init}\n{notify}\n{ping}\n{list}\n{validate}\n{explain}\n{check}\n{verify}\n{audit}\n{unknown_tool}\n"
    );
    let mut output = Vec::new();
    let code = serve_stdio(std::io::Cursor::new(input.as_bytes()), &mut output).unwrap();
    assert_eq!(code, 0);

    let out_str = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = out_str.lines().collect();
    assert_eq!(lines.len(), 9, "notification produces no line: {out_str}");

    let init_resp = strict_parse(lines[0]).unwrap();
    assert_eq!(
        init_resp
            .get("result")
            .and_then(|r| r.get("serverInfo"))
            .and_then(|s| s.get("name"))
            .and_then(Value::as_str),
        Some("ironpost")
    );

    let list_resp = strict_parse(lines[2]).unwrap();
    let tools = list_resp
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(tools.len(), 5);

    let val_resp = strict_parse(lines[3]).unwrap();
    let val_sc = val_resp
        .get("result")
        .and_then(|r| r.get("structuredContent"))
        .unwrap();
    assert_eq!(val_sc.get("rule_count"), Some(&Value::Int("27".into())));

    let exp_resp = strict_parse(lines[4]).unwrap();
    let exp_sc = exp_resp
        .get("result")
        .and_then(|r| r.get("structuredContent"))
        .unwrap();
    assert_eq!(
        exp_sc.get("shadowed_rules"),
        Some(&Value::Array(vec![Value::text("allow-work-read")]))
    );

    let check_resp = strict_parse(lines[5]).unwrap();
    assert_eq!(
        check_resp
            .get("result")
            .and_then(|r| r.get("structuredContent"))
            .and_then(|d| d.get("decision"))
            .and_then(Value::as_str),
        Some("allow")
    );

    let verify_resp = strict_parse(lines[6]).unwrap();
    assert_eq!(
        verify_resp
            .get("result")
            .and_then(|r| r.get("structuredContent"))
            .and_then(|s| s.get("count")),
        Some(&Value::Int("1".into()))
    );

    let audit_resp = strict_parse(lines[7]).unwrap();
    assert_eq!(
        audit_resp
            .get("result")
            .and_then(|r| r.get("structuredContent"))
            .and_then(|s| s.get("format"))
            .and_then(Value::as_str),
        Some("ironpost-audit/1")
    );

    let err_resp = strict_parse(lines[8]).unwrap();
    assert_eq!(
        err_resp.get("error").and_then(|e| e.get("code")),
        Some(&Value::Int("-32601".into()))
    );
}

#[test]
fn mcp_rejects_oversized_line_and_recovers_stream_alignment() {
    let huge = vec![b'x'; MAX_MCP_LINE_BYTES + 32];
    let resp = handle_mcp_line(&huge).expect("oversized line returns JSON-RPC error");
    assert_eq!(
        resp.get("error").and_then(|e| e.get("code")),
        Some(&Value::Int("-32600".into()))
    );

    let mut stream = huge;
    stream.push(b'\n');
    stream.extend_from_slice(br#"{"jsonrpc":"2.0","id":42,"method":"ping"}"#);
    stream.push(b'\n');

    let mut output = Vec::new();
    let code = serve_stdio(std::io::Cursor::new(&stream), &mut output).unwrap();
    assert_eq!(code, 0);
    let out = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert_eq!(
        strict_parse(lines[0])
            .unwrap()
            .get("error")
            .and_then(|e| e.get("code")),
        Some(&Value::Int("-32600".into()))
    );
    assert_eq!(
        strict_parse(lines[1]).unwrap().get("id"),
        Some(&Value::Int("42".into()))
    );
}

#[test]
fn cli_mcp_binary_and_mcp_config_subcommands() {
    let bin = env!("CARGO_BIN_EXE_ironpost");
    let mut child = Command::new(bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"ping"}}"#).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let ping = strict_parse(&String::from_utf8_lossy(&out.stdout)).unwrap();
    assert_eq!(ping.get("id"), Some(&Value::Int("1".into())));

    for client in ["claude-code", "claude-desktop", "cursor"] {
        let cfg = Command::new(bin)
            .args(["mcp-config", client])
            .output()
            .unwrap();
        assert_eq!(cfg.status.code(), Some(0));
        let doc = strict_parse(&String::from_utf8_lossy(&cfg.stdout)).unwrap();
        assert_eq!(
            doc.get("mcpServers")
                .and_then(|m| m.get("ironpost"))
                .and_then(|s| s.get("command"))
                .and_then(Value::as_str),
            Some("ironpost")
        );
    }

    let codex_cfg = Command::new(bin)
        .args(["mcp-config", "codex"])
        .output()
        .unwrap();
    assert_eq!(codex_cfg.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&codex_cfg.stdout).contains("[mcp_servers.ironpost]"));

    let bad_cfg = Command::new(bin)
        .args(["mcp-config", "unknown-client"])
        .output()
        .unwrap();
    assert_eq!(bad_cfg.status.code(), Some(2));
}

fn serde_escape(s: &str) -> String {
    let bytes = ironpost::canonical(&Value::text(s));
    String::from_utf8(bytes).unwrap()
}
