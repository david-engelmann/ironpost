//! Zero-dependency JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `ironpost mcp`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact canonical JSON responses on stdout. Executes zero tool
//! calls and makes zero network requests.

use std::io::{BufRead, Read, Write};
use std::path::Path;

use crate::audit::{append_decision, audit_log, read_log};
use crate::evaluate::evaluate;
use crate::explain::{explain, validate_policy_summary};
use crate::policy::load_policy;
use crate::reader::strict_parse;
use crate::value::Value;
use crate::writer::canonical;

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

fn error_response(id: Value, code: i64, message: &str) -> Value {
    Value::obj(vec![
        ("jsonrpc", Value::text("2.0")),
        ("id", id),
        (
            "error",
            Value::obj(vec![
                ("code", Value::Int(code.to_string())),
                ("message", Value::text(message)),
            ]),
        ),
    ])
}

fn ok_response(id: Value, result: Value) -> Value {
    Value::obj(vec![
        ("jsonrpc", Value::text("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::Str(_) | Value::Int(_) => true,
        Value::Float(n) => n.is_finite(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = String::from_utf8(canonical(&structured)).unwrap_or_default();
    Value::obj(vec![
        (
            "content",
            Value::Array(vec![Value::obj(vec![
                ("type", Value::text("text")),
                ("text", Value::text(&text)),
            ])]),
        ),
        ("structuredContent", structured),
        ("isError", Value::Bool(is_error)),
    ])
}

fn tool_error(message: &str) -> Value {
    Value::obj(vec![
        (
            "content",
            Value::Array(vec![Value::obj(vec![
                ("type", Value::text("text")),
                ("text", Value::text(message)),
            ])]),
        ),
        ("isError", Value::Bool(true)),
    ])
}

fn parse_doc_arg(value: &Value, what: &str) -> Result<Value, String> {
    match value {
        Value::Object(_) => Ok(value.clone()),
        Value::Str(text) => {
            strict_parse(text).map_err(|_| format!("{what} does not parse as strict JSON"))
        }
        _ => Err(format!("{what} must be a JSON object or JSON string")),
    }
}

fn tool_definitions() -> Value {
    let schema_obj = |props: Vec<(&str, Value)>, required: Vec<&str>| -> Value {
        Value::obj(vec![
            ("type", Value::text("object")),
            ("properties", Value::obj(props)),
            (
                "required",
                Value::Array(required.into_iter().map(Value::text).collect()),
            ),
            ("additionalProperties", Value::Bool(false)),
        ])
    };
    let doc_prop = |desc: &str| -> Value { Value::obj(vec![("description", Value::text(desc))]) };
    let str_prop = |desc: &str| -> Value {
        Value::obj(vec![
            ("type", Value::text("string")),
            ("description", Value::text(desc)),
        ])
    };
    let int_prop = |desc: &str| -> Value {
        Value::obj(vec![
            ("type", Value::text("integer")),
            ("minimum", Value::Int("1".to_string())),
            ("description", Value::text(desc)),
        ])
    };
    let annotations = |read_only: bool, idempotent: bool| -> Value {
        Value::obj(vec![
            ("readOnlyHint", Value::Bool(read_only)),
            ("destructiveHint", Value::Bool(false)),
            ("idempotentHint", Value::Bool(idempotent)),
            ("openWorldHint", Value::Bool(false)),
        ])
    };

    Value::Array(vec![
        Value::obj(vec![
            ("name", Value::text("validate_policy")),
            (
                "description",
                Value::text("Strictly validate an ironpost-policy/1 document and return rule counts and lint warnings without writing any files."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![("policy", doc_prop("Policy document object or JSON string"))],
                    vec!["policy"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        Value::obj(vec![
            ("name", Value::text("explain_call")),
            (
                "description",
                Value::text("Perform a read-only evaluation explanation for one ironpost-call/1 record against an ironpost-policy/1 document, reporting winning stage, normalized paths, and shadowed rules."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("policy", doc_prop("Policy document object or JSON string")),
                        ("call", doc_prop("Call record object or JSON string")),
                        ("at", str_prop("Optional ISO-8601 UTC timestamp")),
                    ],
                    vec!["policy", "call"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        Value::obj(vec![
            ("name", Value::text("check_call")),
            (
                "description",
                Value::text("Evaluate one ironpost-call/1 record against an ironpost-policy/1 document and append the decision record to the named JSONL audit log before returning."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("policy", doc_prop("Policy document object or JSON string")),
                        ("call", doc_prop("Call record object or JSON string")),
                        ("log_path", str_prop("Path to the JSON Lines audit log")),
                        ("at", str_prop("ISO-8601 UTC timestamp for the decision")),
                    ],
                    vec!["policy", "call", "log_path", "at"],
                ),
            ),
            ("annotations", annotations(false, false)),
        ]),
        Value::obj(vec![
            ("name", Value::text("verify_log")),
            (
                "description",
                Value::text("Read and strictly validate every decision record in a JSON Lines audit log."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![("log_path", str_prop("Path to the JSON Lines audit log"))],
                    vec!["log_path"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        Value::obj(vec![
            ("name", Value::text("audit_log")),
            (
                "description",
                Value::text("Verify an audit log and return an ironpost-audit/1 report sampling the highest-risk allowed model referrals."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("log_path", str_prop("Path to the JSON Lines audit log")),
                        ("sample", int_prop("Maximum number of ranked records to return")),
                    ],
                    vec!["log_path", "sample"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
    ])
}

fn call_tool(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let Some(obj) = args.as_object() else {
        return Err((INVALID_PARAMS, "tool arguments must be an object".into()));
    };
    let get_req = |k: &str| -> Result<&Value, (i64, String)> {
        obj.iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v)
            .ok_or_else(|| (INVALID_PARAMS, format!("missing required argument {k}")))
    };
    let get_opt =
        |k: &str| -> Option<&Value> { obj.iter().find(|(key, _)| key == k).map(|(_, v)| v) };

    match name {
        "validate_policy" => {
            let policy_val = match parse_doc_arg(get_req("policy")?, "policy") {
                Ok(v) => v,
                Err(msg) => return Ok(tool_error(&msg)),
            };
            match load_policy(&policy_val) {
                Ok(policy) => Ok(tool_result(validate_policy_summary(&policy), false)),
                Err(err) => Ok(tool_error(&err.0)),
            }
        }
        "explain_call" => {
            let call_val = match parse_doc_arg(get_req("call")?, "call") {
                Ok(v) => v,
                Err(msg) => return Ok(tool_error(&msg)),
            };
            let (loaded, err_detail) = match parse_doc_arg(get_req("policy")?, "policy") {
                Ok(doc) => match load_policy(&doc) {
                    Ok(p) => (Some(p), None),
                    Err(e) => (None, Some(e.0)),
                },
                Err(msg) => (None, Some(msg)),
            };
            let at = match get_opt("at") {
                Some(Value::Str(s)) if !s.is_empty() => s.as_str(),
                Some(_) => return Err((INVALID_PARAMS, "at must be a non-empty string".into())),
                None => "1970-01-01T00:00:00+00:00",
            };
            let report = explain(loaded.as_ref(), err_detail.as_deref(), &call_val, at, None);
            Ok(tool_result(report, false))
        }
        "check_call" => {
            let call_val = match parse_doc_arg(get_req("call")?, "call") {
                Ok(v) => v,
                Err(msg) => return Ok(tool_error(&msg)),
            };
            let (loaded, err_detail) = match parse_doc_arg(get_req("policy")?, "policy") {
                Ok(doc) => match load_policy(&doc) {
                    Ok(p) => (Some(p), None),
                    Err(e) => (None, Some(e.0)),
                },
                Err(msg) => (None, Some(msg)),
            };
            let Some(log_path) = get_req("log_path")?.as_str() else {
                return Err((INVALID_PARAMS, "log_path must be a string".into()));
            };
            let Some(at) = get_req("at")?.as_str() else {
                return Err((INVALID_PARAMS, "at must be a string".into()));
            };
            let decision = evaluate(loaded.as_ref(), err_detail.as_deref(), &call_val, at);
            if let Err(err) = append_decision(Path::new(log_path), &decision) {
                return Ok(tool_error(&format!(
                    "the decision could not be appended to the audit log at {log_path}, {}",
                    err.0
                )));
            }
            Ok(tool_result(decision, false))
        }
        "verify_log" => {
            let Some(log_path) = get_req("log_path")?.as_str() else {
                return Err((INVALID_PARAMS, "log_path must be a string".into()));
            };
            match read_log(Path::new(log_path)) {
                Ok(records) => {
                    let count = records.len();
                    Ok(tool_result(
                        Value::obj(vec![
                            ("count", Value::Int(count.to_string())),
                            ("records", Value::Array(records)),
                        ]),
                        false,
                    ))
                }
                Err(err) => Ok(tool_error(&format!("{err}"))),
            }
        }
        "audit_log" => {
            let Some(log_path) = get_req("log_path")?.as_str() else {
                return Err((INVALID_PARAMS, "log_path must be a string".into()));
            };
            let sample_val = get_req("sample")?;
            let Some(sample) = sample_val.int_usize_saturated() else {
                return Err((INVALID_PARAMS, "sample must be a positive integer".into()));
            };
            if sample == 0 {
                return Err((
                    INVALID_PARAMS,
                    "the sample size must stand at one or above".into(),
                ));
            }
            match audit_log(Path::new(log_path), sample) {
                Ok(report) => Ok(tool_result(report, false)),
                Err(err) => Ok(tool_error(&format!("{err}"))),
            }
        }
        _ => Err((METHOD_NOT_FOUND, format!("unknown tool {name}"))),
    }
}

/// Process a single JSON-RPC 2.0 request line and return the optional response value.
pub fn handle_mcp_line(bytes: &[u8]) -> Option<Value> {
    if bytes.len() > MAX_MCP_LINE_BYTES {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "request line exceeds 1 MiB limit",
        ));
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Some(error_response(Value::Null, PARSE_ERROR, "Parse error"));
    };
    if text
        .trim_matches(|ch| matches!(ch, ' ' | '\t' | '\r' | '\n'))
        .is_empty()
    {
        return None;
    }
    let Ok(message) = strict_parse(text) else {
        return Some(error_response(Value::Null, PARSE_ERROR, "Parse error"));
    };
    if message.as_object().is_none() {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "Invalid Request",
        ));
    }
    let id = message.get("id").cloned();
    let method = match (message.get("jsonrpc"), message.get("method")) {
        (Some(Value::Str(v)), Some(Value::Str(m))) if v == "2.0" => m.as_str(),
        _ => {
            return Some(error_response(
                id.filter(valid_id).unwrap_or(Value::Null),
                INVALID_REQUEST,
                "Invalid Request",
            ));
        }
    };
    let req_id = id?;
    if !valid_id(&req_id) {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "Invalid Request",
        ));
    }

    match method {
        "initialize" => {
            let requested = message
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            let version = if SUPPORTED_VERSIONS.contains(&requested) {
                requested
            } else {
                DEFAULT_PROTOCOL_VERSION
            };
            Some(ok_response(
                req_id,
                Value::obj(vec![
                    ("protocolVersion", Value::text(version)),
                    (
                        "capabilities",
                        Value::obj(vec![(
                            "tools",
                            Value::obj(vec![("listChanged", Value::Bool(false))]),
                        )]),
                    ),
                    (
                        "serverInfo",
                        Value::obj(vec![
                            ("name", Value::text("ironpost")),
                            ("version", Value::text(env!("CARGO_PKG_VERSION"))),
                        ]),
                    ),
                ]),
            ))
        }
        "ping" => Some(ok_response(req_id, Value::obj(vec![]))),
        "tools/list" => Some(ok_response(
            req_id,
            Value::obj(vec![("tools", tool_definitions())]),
        )),
        "tools/call" => {
            let Some(params) = message.get("params").and_then(|p| p.as_object()) else {
                return Some(error_response(
                    req_id,
                    INVALID_PARAMS,
                    "tools/call requires params object",
                ));
            };
            let Some(tool_name) = params
                .iter()
                .find(|(k, _)| k == "name")
                .and_then(|(_, v)| v.as_str())
            else {
                return Some(error_response(
                    req_id,
                    INVALID_PARAMS,
                    "tools/call requires string name",
                ));
            };
            let empty_args = Value::obj(vec![]);
            let arguments = params
                .iter()
                .find(|(k, _)| k == "arguments")
                .map(|(_, v)| v)
                .unwrap_or(&empty_args);
            match call_tool(tool_name, arguments) {
                Ok(res) => Some(ok_response(req_id, res)),
                Err((code, msg)) => Some(error_response(req_id, code, &msg)),
            }
        }
        _ => Some(error_response(req_id, METHOD_NOT_FOUND, "Method not found")),
    }
}

fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> std::io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((limit + 1) as u64);
    let read = limited.read_until(b'\n', &mut buf)?;
    if read == 0 {
        return Ok(None);
    }
    if buf.len() > limit && !buf.ends_with(b"\n") {
        // Drain remainder of the oversized line so the stream stays aligned on the next message.
        let mut discard = [0u8; 4096];
        loop {
            let available = reader.fill_buf()?;
            if available.is_empty() {
                break;
            }
            if let Some(pos) = available.iter().position(|b| *b == b'\n') {
                reader.consume(pos + 1);
                break;
            }
            let len = available.len().min(discard.len());
            discard[..len].copy_from_slice(&available[..len]);
            reader.consume(len);
        }
    }
    Ok(Some(buf))
}

/// Serve MCP JSON-RPC 2.0 requests from `reader` and write canonical JSON lines to `writer`.
pub fn serve_stdio<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> Result<i32, String> {
    while let Some(line) =
        read_bounded_line(&mut reader, MAX_MCP_LINE_BYTES).map_err(|e| e.to_string())?
    {
        if let Some(response) = handle_mcp_line(&line) {
            let encoded = canonical(&response);
            writer
                .write_all(&encoded)
                .and_then(|()| writer.write_all(b"\n"))
                .and_then(|()| writer.flush())
                .map_err(|e| format!("stdout write failed: {e}"))?;
        }
    }
    Ok(0)
}

/// Format copy-ready MCP configuration for the requested client.
pub fn format_mcp_config(client: Option<&str>) -> Result<String, String> {
    let json_cfg = concat!(
        "{\n",
        "  \"mcpServers\": {\n",
        "    \"ironpost\": {\n",
        "      \"command\": \"ironpost\",\n",
        "      \"args\": [\"mcp\"]\n",
        "    }\n",
        "  }\n",
        "}"
    );
    let codex_toml = "[mcp_servers.ironpost]\ncommand = \"ironpost\"\nargs = [\"mcp\"]";
    match client {
        None | Some("claude-code") | Some("claude-desktop") | Some("cursor") => {
            Ok(json_cfg.to_string())
        }
        Some("codex") => Ok(codex_toml.to_string()),
        Some(other) => Err(format!(
            "invalid choice: {other} (expected claude-code, claude-desktop, codex, or cursor)"
        )),
    }
}
