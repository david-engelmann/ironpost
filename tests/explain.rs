#[allow(dead_code)]
mod common;

use std::path::PathBuf;
use std::process::{Command, Stdio};

use ironpost::{
    canonical, evaluate_with_transport, explain, format_explain_pretty, load_policy, strict_parse,
    validate_policy_summary, JudgeTransport, TransportError, Value, EXPLAIN_FORMAT,
    POLICY_SUMMARY_FORMAT,
};

struct StaticJudge(&'static str);

impl JudgeTransport for StaticJudge {
    fn consult(&self, _request: &Value) -> Result<String, TransportError> {
        Ok(self.0.to_string())
    }
}

fn root() -> PathBuf {
    common::root()
}

fn temp_dir(tag: &str) -> PathBuf {
    common::temp_dir_with("ironpost-explain-test", tag)
}

#[test]
fn starter_policy_validates_with_zero_warnings_and_exact_counts() {
    let raw =
        std::fs::read_to_string(root().join("examples/policies/coding_agent_policy.json")).unwrap();
    let doc = strict_parse(&raw).unwrap();
    let policy = load_policy(&doc).unwrap();
    let summary = validate_policy_summary(&policy);
    assert_eq!(
        summary.get("format").and_then(Value::as_str),
        Some(POLICY_SUMMARY_FORMAT)
    );
    assert_eq!(summary.get("default").and_then(Value::as_str), Some("deny"));
    assert_eq!(summary.get("rule_count"), Some(&Value::Int("27".into())));
    assert_eq!(
        summary.get("warnings"),
        Some(&Value::Array(Vec::new())),
        "starter policy should carry zero lint warnings"
    );
}

#[test]
fn validate_flags_missing_traversal_guard_interpreter_allow_and_default_allow() {
    let raw = r#"{
      "format": "ironpost-policy/1",
      "default": "allow",
      "rules": [
        {
          "id": "allow-work",
          "kind": "file",
          "action": "allow",
          "reason": "workspace reads",
          "match": {"operation": {"exact": "read"}, "path": {"prefix": "/work/"}}
        },
        {
          "id": "rewrite-move",
          "kind": "file",
          "action": "rewrite",
          "reason": "stage moves",
          "match": {"operation": {"exact": "move"}, "path2": {"prefix": "/stage/"}},
          "substitute": {"path2": "/stage/out"}
        },
        {
          "id": "allow-bash",
          "kind": "shell",
          "action": "allow",
          "reason": "allow bash",
          "match": {"argv0": {"exact": "bash"}}
        }
      ]
    }"#;
    let doc = strict_parse(raw).unwrap();
    let policy = load_policy(&doc).unwrap();
    let summary = validate_policy_summary(&policy);
    let warnings = summary.get("warnings").and_then(Value::as_array).unwrap();
    let codes: Vec<(&str, Option<&str>)> = warnings
        .iter()
        .map(|w| {
            (
                w.get("code").and_then(Value::as_str).unwrap(),
                w.get("rule").and_then(Value::as_str),
            )
        })
        .collect();
    assert!(codes.contains(&("default_allow", None)));
    assert!(codes.contains(&("missing_traversal_guard", Some("allow-work"))));
    assert!(codes.contains(&("missing_traversal_guard", Some("rewrite-move"))));
    assert!(codes.contains(&("interpreter_allowed", Some("allow-bash"))));
}

#[test]
fn explain_matches_evaluate_byte_for_byte_and_reports_shadowed_rules() {
    let raw =
        std::fs::read_to_string(root().join("examples/policies/coding_agent_policy.json")).unwrap();
    let policy_doc = strict_parse(&raw).unwrap();
    let policy = load_policy(&policy_doc).unwrap();
    let at = "2031-05-04T12:00:00+00:00";

    // Traversal path matches both deny-parent-mid and allow-work-read; deny wins and shadows allow-work-read.
    let traversal = strict_parse(
        r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}"#,
    )
    .unwrap();
    let expected = evaluate_with_transport(Some(&policy), None, &traversal, at, None);
    let report = explain(Some(&policy), None, &traversal, at, None);
    assert_eq!(
        report.get("format").and_then(Value::as_str),
        Some(EXPLAIN_FORMAT)
    );
    assert_eq!(report.get("decision"), Some(&expected));
    assert_eq!(
        report.get("winning_stage").and_then(Value::as_str),
        Some("deny_rule")
    );
    assert_eq!(
        report.get("deny_matches"),
        Some(&Value::Array(vec![Value::text("deny-parent-mid")]))
    );
    assert_eq!(
        report.get("surviving_matches"),
        Some(&Value::Array(vec![Value::text("allow-work-read")]))
    );
    assert_eq!(
        report.get("shadowed_rules"),
        Some(&Value::Array(vec![Value::text("allow-work-read")]))
    );
    let norm = report.get("normalized").unwrap();
    assert_eq!(
        norm.get("path_raw").and_then(Value::as_str),
        Some("/work/../etc/passwd")
    );
    assert_eq!(
        norm.get("path_norm").and_then(Value::as_str),
        Some("/etc/passwd")
    );

    // Move destination traversal normalizes path2 as well.
    let move_call = strict_parse(
        r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/var/../etc/hosts"}"#,
    )
    .unwrap();
    let move_report = explain(Some(&policy), None, &move_call, at, None);
    assert_eq!(
        move_report
            .get("normalized")
            .and_then(|n| n.get("path2_norm"))
            .and_then(Value::as_str),
        Some("/etc/hosts")
    );

    // Judge referral through FixtureTransport produces winning_stage "model" and decision parity.
    let shell_call =
        strict_parse(r#"{"format":"ironpost-call/1","kind":"shell","argv":["cargo","test"]}"#)
            .unwrap();
    let reply = r#"{"model":"jev-1.14.0","answers":{"verdict":{"type":"choice","choice":"allow","confidence":0.93,"probabilities":{"allow":0.93,"deny":0.03,"escalate":0.03,"other":0.01}},"risk":{"type":"score","score":3.2,"probabilities":{}}},"usage":{"input_tokens":10,"output_tokens":5}}"#;
    let transport = StaticJudge(reply);
    let expected_judge =
        evaluate_with_transport(Some(&policy), None, &shell_call, at, Some(&transport));
    let judge_report = explain(Some(&policy), None, &shell_call, at, Some(&transport));
    assert_eq!(
        canonical(judge_report.get("decision").unwrap()),
        canonical(&expected_judge)
    );
    assert_eq!(
        judge_report.get("winning_stage").and_then(Value::as_str),
        Some("model")
    );

    let pretty = format_explain_pretty(&judge_report);
    assert!(pretty.contains("decision   allow") && pretty.contains("jev-1.14.0"));
    assert!(!pretty.contains('\u{2014}') && !pretty.contains('\u{2013}'));
}

#[test]
fn explain_handles_malformed_and_policy_error_stages() {
    let at = "2031-05-04T12:00:00+00:00";
    let bad_call = strict_parse(r#"{"format":"ironpost-call/1","kind":"unknown"}"#).unwrap();
    let r1 = explain(None, Some("broken"), &bad_call, at, None);
    assert_eq!(
        r1.get("winning_stage").and_then(Value::as_str),
        Some("malformed")
    );

    let ok_call =
        strict_parse(r#"{"format":"ironpost-call/1","kind":"shell","argv":["ls"]}"#).unwrap();
    let r2 = explain(None, Some("broken"), &ok_call, at, None);
    assert_eq!(
        r2.get("winning_stage").and_then(Value::as_str),
        Some("policy_error")
    );
}

#[test]
fn cli_validate_and_explain_cover_outputs_exit_codes_and_zero_log_writes() {
    let bin = env!("CARGO_BIN_EXE_ironpost");
    let starter = root().join("examples/policies/coding_agent_policy.json");
    let broken = root().join("tests/fixtures/policy-broken.json");
    let allow_call = root().join("tests/fixtures/call-shell-allow.json");
    let deny_call = root().join("tests/fixtures/call-shell-deny.json");
    let dir = temp_dir("cli-validate-explain");

    let ok_val = Command::new(bin)
        .args(["validate", "--policy"])
        .arg(&starter)
        .output()
        .unwrap();
    assert_eq!(ok_val.status.code(), Some(0));
    let val_doc = strict_parse(&String::from_utf8_lossy(&ok_val.stdout)).unwrap();
    assert_eq!(
        val_doc.get("format").and_then(Value::as_str),
        Some(POLICY_SUMMARY_FORMAT)
    );

    let bad_val = Command::new(bin)
        .args(["validate", "--policy"])
        .arg(&broken)
        .output()
        .unwrap();
    assert_eq!(bad_val.status.code(), Some(1));
    assert!(bad_val.stdout.is_empty());
    assert!(!bad_val.stderr.is_empty());

    let missing_val = Command::new(bin)
        .args(["validate", "--policy"])
        .arg(dir.join("missing.json"))
        .output()
        .unwrap();
    assert_eq!(missing_val.status.code(), Some(2));

    let full_policy = root().join("tests/fixtures/policy-full.json");
    let exp_allow = Command::new(bin)
        .args(["explain", "--policy"])
        .arg(&full_policy)
        .arg(&allow_call)
        .output()
        .unwrap();
    assert_eq!(exp_allow.status.code(), Some(0));
    let exp_doc = strict_parse(&String::from_utf8_lossy(&exp_allow.stdout)).unwrap();
    assert_eq!(
        exp_doc.get("format").and_then(Value::as_str),
        Some(EXPLAIN_FORMAT)
    );

    let exp_deny = Command::new(bin)
        .args(["explain", "--pretty", "--policy"])
        .arg(&full_policy)
        .arg(&deny_call)
        .output()
        .unwrap();
    assert_eq!(exp_deny.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&exp_deny.stdout).contains("decision   deny"));

    // Confirm --pretty refuses inline argument and broken stdout exits 2.
    let bad_pretty = Command::new(bin)
        .args(["explain", "--pretty=yes", "--policy"])
        .arg(&full_policy)
        .arg(&allow_call)
        .output()
        .unwrap();
    assert_eq!(bad_pretty.status.code(), Some(2));

    let dead_out = Command::new(bin)
        .args(["explain", "--policy"])
        .arg(&full_policy)
        .arg(&allow_call)
        .stdout(common::dead_stream())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(dead_out.status.code(), Some(2));

    // Confirm validate and explain wrote zero files in the temp dir.
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}
