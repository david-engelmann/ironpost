//! WebAssembly bindings and pure simulation harness for the ironpost playground.

use ironpost::{
    call_digest, canonical, explain, load_policy, strict_parse, validate_policy_summary,
    JudgeTransport, Policy, TransportError, Value,
};
use wasm_bindgen::prelude::*;

const PLAYGROUND_TIME: &str = "2026-12-09T00:00:00+00:00";

struct SimulatedJudge {
    mode: String,
    choice: String,
    confidence: f64,
}

impl SimulatedJudge {
    fn reply_body(&self) -> Result<String, TransportError> {
        match self.mode.as_str() {
            "transport_failure" => Err(TransportError(
                "simulated judge transport failure".to_string(),
            )),
            "silence" => Ok(String::new()),
            "malformed_reply" => Ok("{malformed-json".to_string()),
            _ => Ok(build_reply_json(&self.choice, self.confidence)),
        }
    }
}

impl JudgeTransport for SimulatedJudge {
    fn consult(&self, _request: &Value) -> Result<String, TransportError> {
        self.reply_body()
    }
}

fn to_canonical_string(value: &Value) -> String {
    String::from_utf8(canonical(value)).expect("canonical JSON is valid UTF-8")
}

fn clamp_confidence(raw: f64) -> f64 {
    if raw.is_nan() {
        0.5
    } else {
        raw.clamp(0.0, 1.0)
    }
}

fn normalize_choice(raw: &str) -> &'static str {
    match raw {
        "allow" => "allow",
        "deny" => "deny",
        "escalate" => "escalate",
        "other" => "other",
        _ => "allow",
    }
}

fn build_reply_json(choice: &str, raw_confidence: f64) -> String {
    let chosen = normalize_choice(choice);
    let conf = clamp_confidence(raw_confidence);
    let rem = ((1.0 - conf) / 3.0 * 10000.0).round() / 10000.0;
    let p_chosen = (conf * 10000.0).round() / 10000.0;
    let probs = ["allow", "deny", "escalate", "other"]
        .into_iter()
        .map(|label| {
            let v = if label == chosen { p_chosen } else { rem };
            (label, Value::Float(v))
        })
        .collect();
    let risk_score = match chosen {
        "allow" => "2",
        "deny" => "9",
        _ => "5",
    };
    let doc = Value::obj(vec![(
        "answers",
        Value::obj(vec![
            ("risk", Value::obj(vec![("score", Value::Int(risk_score.into()))])),
            (
                "verdict",
                Value::obj(vec![
                    ("choice", Value::text(chosen)),
                    ("probabilities", Value::obj(probs)),
                ]),
            ),
        ]),
    )]);
    to_canonical_string(&doc)
}

fn load_with_escalation(
    policy_text: &str,
    escalation_override: &str,
) -> (Option<Policy>, Option<String>, Value) {
    let parsed = match strict_parse(policy_text) {
        Ok(doc) => doc,
        Err(err) => {
            return (
                None,
                Some(err.to_string()),
                Value::obj(vec![
                    ("valid", Value::Bool(false)),
                    ("error", Value::text(&err.to_string())),
                ]),
            );
        }
    };
    let mut policy = match load_policy(&parsed) {
        Ok(p) => p,
        Err(err) => {
            return (
                None,
                Some(err.to_string()),
                Value::obj(vec![
                    ("valid", Value::Bool(false)),
                    ("error", Value::text(&err.to_string())),
                ]),
            );
        }
    };
    if matches!(escalation_override, "queue" | "none") {
        if let Some(ref mut j) = policy.judgment {
            j.escalation = escalation_override.to_string();
        }
    }
    let summary = validate_policy_summary(&policy);
    (Some(policy), None, summary)
}

/// Validate a policy JSON string and return a canonical JSON summary or error envelope.
#[wasm_bindgen]
pub fn validate_policy_json(policy_text: &str) -> String {
    let (_policy, _err, summary) = load_with_escalation(policy_text, "");
    to_canonical_string(&summary)
}

/// Return canonical JSON and SHA-256 digest for any valid ironpost JSON document.
#[wasm_bindgen]
pub fn canonical_and_digest_json(doc_text: &str) -> String {
    match strict_parse(doc_text) {
        Ok(value) => to_canonical_string(&Value::obj(vec![
            ("canonical", Value::text(&to_canonical_string(&value))),
            ("digest", Value::text(&call_digest(&value))),
            ("ok", Value::Bool(true)),
        ])),
        Err(err) => to_canonical_string(&Value::obj(vec![
            ("error", Value::text(&err.to_string())),
            ("ok", Value::Bool(false)),
        ])),
    }
}

/// Evaluate and explain a call against a policy with simulated judge controls.
#[wasm_bindgen]
pub fn evaluate_playground(
    policy_text: &str,
    call_text: &str,
    judge_mode: &str,
    verdict_choice: &str,
    confidence: f64,
    escalation_override: &str,
) -> String {
    let (policy_opt, policy_err, summary) = load_with_escalation(policy_text, escalation_override);
    let judge = SimulatedJudge {
        mode: judge_mode.to_string(),
        choice: verdict_choice.to_string(),
        confidence,
    };
    let transport: Option<&dyn JudgeTransport> = if judge_mode == "disabled" {
        None
    } else {
        Some(&judge)
    };
    let simulated_reply = if judge_mode == "disabled" {
        Value::Null
    } else {
        match judge.reply_body() {
            Ok(body) => Value::text(&body),
            Err(err) => Value::text(&format!("transport_error: {}", err)),
        }
    };

    match strict_parse(call_text) {
        Ok(call_doc) => {
            let explanation = explain(
                policy_opt.as_ref(),
                policy_err.as_deref(),
                &call_doc,
                PLAYGROUND_TIME,
                transport,
            );
            let out = Value::obj(vec![
                ("call_canonical", Value::text(&to_canonical_string(&call_doc))),
                ("call_digest", Value::text(&call_digest(&call_doc))),
                ("explain", explanation),
                ("parse_error", Value::Null),
                ("policy_summary", summary),
                ("simulated_reply", simulated_reply),
            ]);
            to_canonical_string(&out)
        }
        Err(err) => {
            let malformed = Value::text(&err.to_string());
            let synthetic_explain = Value::obj(vec![
                ("call_kind", Value::Null),
                (
                    "decision",
                    Value::obj(vec![
                        ("at", Value::text(PLAYGROUND_TIME)),
                        ("call_digest", Value::text("")),
                        ("decision", Value::text("deny")),
                        ("format", Value::text("ironpost-decision/1")),
                        ("interpreter", Value::Bool(false)),
                        ("reason", malformed.clone()),
                        ("rewritten_call", Value::Null),
                        (
                            "source",
                            Value::obj(vec![
                                ("detail", malformed.clone()),
                                ("type", Value::text("malformed")),
                            ]),
                        ),
                    ]),
                ),
                ("deny_matches", Value::Array(Vec::new())),
                ("format", Value::text("ironpost-explain/1")),
                ("interpreter", Value::Bool(false)),
                ("normalized", Value::obj(Vec::new())),
                ("shadowed_rules", Value::Array(Vec::new())),
                ("surviving_matches", Value::Array(Vec::new())),
                ("winning_stage", Value::text("malformed")),
            ]);
            let out = Value::obj(vec![
                ("call_canonical", Value::Null),
                ("call_digest", Value::Null),
                ("explain", synthetic_explain),
                ("parse_error", malformed),
                ("policy_summary", summary),
                ("simulated_reply", simulated_reply),
            ]);
            to_canonical_string(&out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLICY: &str = r#"{
      "format": "ironpost-policy/1",
      "default": "deny",
      "judgment": {
        "model": "jev-1.14.0",
        "threshold": 0.75,
        "escalation": "queue"
      },
      "rules": [
        {
          "id": "deny-traversal",
          "kind": "file",
          "action": "deny",
          "reason": "block parent segments",
          "match": { "path": { "glob": "*..*" } }
        },
        {
          "id": "allow-read",
          "kind": "file",
          "action": "allow",
          "reason": "allow workspace reads",
          "match": {
            "operation": { "exact": "read" },
            "path": { "prefix": "/work/" }
          }
        },
        {
          "id": "rewrite-write",
          "kind": "file",
          "action": "rewrite",
          "reason": "stage writes",
          "match": {
            "operation": { "exact": "write" },
            "path": { "prefix": "/work/out/" }
          },
          "substitute": { "path": "/work/staging/out.txt" }
        },
        {
          "id": "judge-shell",
          "kind": "shell",
          "action": "judge",
          "reason": "refer shell commands",
          "match": { "argv0": { "glob": "*" } }
        }
      ]
    }"#;

    fn run_eval(call: &str, mode: &str, choice: &str, conf: f64, esc: &str) -> Value {
        let out = evaluate_playground(POLICY, call, mode, choice, conf, esc);
        strict_parse(&out).expect("playground output must be valid JSON")
    }

    #[test]
    fn validate_and_digest_helpers_report_valid_and_invalid_inputs() {
        let ok = strict_parse(&validate_policy_json(POLICY)).unwrap();
        assert_eq!(ok.get("rule_count"), Some(&Value::Int("4".into())));

        let bad = strict_parse(&validate_policy_json("{")).unwrap();
        assert_eq!(bad.get("valid"), Some(&Value::Bool(false)));

        let dig = strict_parse(&canonical_and_digest_json(r#"{"b":2,"a":1}"#)).unwrap();
        assert_eq!(dig.get("ok"), Some(&Value::Bool(true)));
        assert_eq!(
            dig.get("canonical").and_then(Value::as_str),
            Some(r#"{"a":1,"b":2}"#)
        );
        assert_eq!(
            dig.get("digest").and_then(Value::as_str).map(str::len),
            Some(71)
        );
        assert!(dig
            .get("digest")
            .and_then(Value::as_str)
            .unwrap()
            .starts_with("sha256:"));
    }

    #[test]
    fn static_deny_shadows_allow_and_rewrite_returns_substituted_call() {
        let trav = run_eval(
            r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}"#,
            "normal",
            "allow",
            0.9,
            "queue",
        );
        let exp = trav.get("explain").unwrap();
        assert_eq!(
            exp.get("winning_stage").and_then(Value::as_str),
            Some("deny_rule")
        );
        assert_eq!(
            exp.get("decision")
                .and_then(|d| d.get("decision"))
                .and_then(Value::as_str),
            Some("deny")
        );

        let rew = run_eval(
            r#"{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/a.txt"}"#,
            "normal",
            "allow",
            0.9,
            "queue",
        );
        let exp_rew = rew.get("explain").unwrap();
        assert_eq!(
            exp_rew
                .get("decision")
                .and_then(|d| d.get("decision"))
                .and_then(Value::as_str),
            Some("rewrite")
        );
    }

    #[test]
    fn confidence_slider_and_failure_classes_follow_contract() {
        let shell_call =
            r#"{"format":"ironpost-call/1","kind":"shell","argv":["pytest","-q"]}"#;

        let above = run_eval(shell_call, "normal", "allow", 0.80, "queue");
        assert_eq!(
            above
                .get("explain")
                .and_then(|e| e.get("decision"))
                .and_then(|d| d.get("decision"))
                .and_then(Value::as_str),
            Some("allow")
        );

        let below_queue = run_eval(shell_call, "normal", "allow", 0.60, "queue");
        assert_eq!(
            below_queue
                .get("explain")
                .and_then(|e| e.get("decision"))
                .and_then(|d| d.get("decision"))
                .and_then(Value::as_str),
            Some("escalate")
        );

        let below_none = run_eval(shell_call, "normal", "allow", 0.60, "none");
        assert_eq!(
            below_none
                .get("explain")
                .and_then(|e| e.get("decision"))
                .and_then(|d| d.get("decision"))
                .and_then(Value::as_str),
            Some("deny")
        );

        for mode in ["transport_failure", "silence", "malformed_reply", "disabled"] {
            let res = run_eval(shell_call, mode, "allow", 0.99, "none");
            assert_eq!(
                res.get("explain")
                    .and_then(|e| e.get("decision"))
                    .and_then(|d| d.get("decision"))
                    .and_then(Value::as_str),
                Some("deny"),
                "failure mode {mode} under escalation=none must fail closed"
            );
        }
    }
}
