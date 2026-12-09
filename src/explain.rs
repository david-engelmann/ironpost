//! Policy validation summaries and read-only call explanation.
//!
//! Neither operation writes to any audit log or executes any call.
//! `validate_policy_summary` inspects a loaded policy for rule counts
//! and authoring hazards such as missing `..` traversal deny guards on
//! prefix file rules. `explain` evaluates a call through
//! `evaluate_with_transport` and reports the winning stage, normalized
//! fields, matching deny rules, and shadowed permissive rules.

use crate::call::validate_call;
use crate::evaluate::evaluate_with_transport;
use crate::matching::{match_text, normpath, rule_matches};
use crate::policy::{Matcher, Policy, Rule};
use crate::transport::JudgeTransport;
use crate::value::Value;
use crate::{EXPLAIN_FORMAT, INTERPRETERS, POLICY_SUMMARY_FORMAT};

fn warning_entry(code: &str, rule: Option<&str>, message: &str) -> Value {
    Value::obj(vec![
        ("code", Value::text(code)),
        (
            "rule",
            match rule {
                Some(id) => Value::text(id),
                None => Value::Null,
            },
        ),
        ("message", Value::text(message)),
    ])
}

fn matcher_reaches_interpreter(matcher: &Matcher) -> bool {
    INTERPRETERS
        .iter()
        .any(|shell| match_text(matcher, shell) || match_text(matcher, &format!("/bin/{shell}")))
}

fn rule_allows_operation(rule: &Rule, operation: &str) -> bool {
    match &rule.match_.operation {
        None => true,
        Some(matcher) => match_text(matcher, operation),
    }
}

fn sample_operation_for_rule(rule: &Rule, prefer_move: bool) -> &'static str {
    if prefer_move && rule_allows_operation(rule, "move") {
        return "move";
    }
    for op in ["read", "write", "list", "delete", "move"] {
        if rule_allows_operation(rule, op) {
            return op;
        }
    }
    "read"
}

fn probe_traversal_path(prefix: &str) -> String {
    let trimmed = prefix.trim_end_matches('/');
    if trimmed.is_empty() {
        "/../etc/ironpost-probe".to_string()
    } else {
        format!("{trimmed}/../etc/ironpost-probe")
    }
}

fn file_deny_catches_probe(policy: &Policy, op: &str, path: &str, path2: Option<&str>) -> bool {
    let mut pairs = vec![
        ("format", Value::text("ironpost-call/1")),
        ("kind", Value::text("file")),
        ("operation", Value::text(op)),
        ("path", Value::text(path)),
    ];
    if let Some(dest) = path2 {
        pairs.push(("path2", Value::text(dest)));
    }
    let call = Value::obj(pairs);
    policy
        .rules
        .iter()
        .filter(|r| r.kind == "file" && r.action == "deny")
        .any(|r| rule_matches(r, &call))
}

/// Produce a deterministic summary and lint warning report for a loaded policy.
pub fn validate_policy_summary(policy: &Policy) -> Value {
    let mut shell_count = 0usize;
    let mut file_count = 0usize;
    let mut network_count = 0usize;
    let mut allow_count = 0usize;
    let mut deny_count = 0usize;
    let mut rewrite_count = 0usize;
    let mut judge_count = 0usize;

    for rule in &policy.rules {
        match rule.kind.as_str() {
            "shell" => shell_count += 1,
            "file" => file_count += 1,
            _ => network_count += 1,
        }
        match rule.action.as_str() {
            "allow" => allow_count += 1,
            "deny" => deny_count += 1,
            "rewrite" => rewrite_count += 1,
            _ => judge_count += 1,
        }
    }

    let mut warnings = Vec::new();
    if policy.default == "allow" {
        warnings.push(warning_entry(
            "default_allow",
            None,
            "policy default is allow so unmatched calls proceed",
        ));
    }
    for rule in &policy.rules {
        if rule.kind == "shell" && rule.action == "allow" {
            if let Some(argv0) = &rule.match_.argv0 {
                if matcher_reaches_interpreter(argv0) {
                    warnings.push(warning_entry(
                        "interpreter_allowed",
                        Some(&rule.id),
                        "allow rule matches a shell interpreter whose command string is opaque",
                    ));
                }
            }
        }
        if rule.kind == "file" && (rule.action == "allow" || rule.action == "rewrite") {
            if let Some(Matcher::Prefix(prefix)) = &rule.match_.path {
                let op = sample_operation_for_rule(rule, rule.match_.path2.is_some());
                let probe_path = probe_traversal_path(prefix);
                let probe_dest = if op == "move" {
                    Some("/work/ironpost-probe")
                } else {
                    None
                };
                if !file_deny_catches_probe(policy, op, &probe_path, probe_dest) {
                    warnings.push(warning_entry(
                        "missing_traversal_guard",
                        Some(&rule.id),
                        "prefix file rule on path has no matching parent-traversal deny guard",
                    ));
                }
            }
            if let Some(Matcher::Prefix(prefix2)) = &rule.match_.path2 {
                let op = sample_operation_for_rule(rule, true);
                if op == "move" {
                    let probe_dest = probe_traversal_path(prefix2);
                    if !file_deny_catches_probe(
                        policy,
                        "move",
                        "/work/ironpost-probe",
                        Some(&probe_dest),
                    ) {
                        warnings.push(warning_entry(
                            "missing_traversal_guard",
                            Some(&rule.id),
                            "prefix file rule on path2 has no matching parent-traversal deny guard",
                        ));
                    }
                }
            }
        }
    }

    let judgment = match &policy.judgment {
        Some(j) => Value::obj(vec![
            ("model", Value::text(&j.model)),
            ("threshold", Value::Float(j.threshold)),
            ("escalation", Value::text(&j.escalation)),
        ]),
        None => Value::Null,
    };

    Value::obj(vec![
        ("format", Value::text(POLICY_SUMMARY_FORMAT)),
        ("default", Value::text(&policy.default)),
        ("rule_count", Value::Int(policy.rules.len().to_string())),
        (
            "counts_by_kind",
            Value::obj(vec![
                ("shell", Value::Int(shell_count.to_string())),
                ("file", Value::Int(file_count.to_string())),
                ("network", Value::Int(network_count.to_string())),
            ]),
        ),
        (
            "counts_by_action",
            Value::obj(vec![
                ("allow", Value::Int(allow_count.to_string())),
                ("deny", Value::Int(deny_count.to_string())),
                ("rewrite", Value::Int(rewrite_count.to_string())),
                ("judge", Value::Int(judge_count.to_string())),
            ]),
        ),
        ("judgment", judgment),
        ("warnings", Value::Array(warnings)),
    ])
}

fn normalized_fields(call: &Value, kind: &str) -> Value {
    match kind {
        "file" => {
            let path_raw = call.get("path").and_then(Value::as_str).unwrap_or("");
            let mut pairs = vec![
                ("path_raw", Value::text(path_raw)),
                ("path_norm", Value::text(&normpath(path_raw))),
            ];
            if let Some(path2_raw) = call.get("path2").and_then(Value::as_str) {
                pairs.push(("path2_raw", Value::text(path2_raw)));
                pairs.push(("path2_norm", Value::text(&normpath(path2_raw))));
            }
            Value::obj(pairs)
        }
        "network" => {
            let method = call.get("method").and_then(Value::as_str).unwrap_or("");
            let host = call.get("host").and_then(Value::as_str).unwrap_or("");
            let port = call.get("port").cloned().unwrap_or(Value::Null);
            Value::obj(vec![
                ("method", Value::text(method)),
                ("host", Value::text(host)),
                ("port", port),
            ])
        }
        _ => {
            let argv0 = call
                .get("argv")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(Value::as_str)
                .unwrap_or("");
            let basename = argv0.rsplit('/').next().unwrap_or(argv0);
            Value::obj(vec![
                ("argv0", Value::text(argv0)),
                ("basename", Value::text(basename)),
            ])
        }
    }
}

/// Explain how a parsed call document is evaluated against a policy without
/// writing to any audit log.
pub fn explain(
    policy: Option<&Policy>,
    policy_error: Option<&str>,
    document: &Value,
    at: &str,
    transport: Option<&dyn JudgeTransport>,
) -> Value {
    let decision = evaluate_with_transport(policy, policy_error, document, at, transport);
    let source = decision.get("source");
    let source_type = source
        .and_then(|s| s.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let winning_rule = source
        .and_then(|s| s.get("rule"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let interpreter = decision
        .get("interpreter")
        .and_then(|v| match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        })
        .unwrap_or(false);

    let call = validate_call(document).ok();
    let (call_kind, normalized, deny_matches, surviving_matches, shadowed_rules) =
        match (&call, policy) {
            (Some(validated), Some(loaded)) => {
                let kind = validated
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let norm = normalized_fields(validated, &kind);
                let mut denies = Vec::new();
                let mut surviving = Vec::new();
                for rule in loaded.rules.iter().filter(|r| r.kind == kind) {
                    if rule_matches(rule, validated) {
                        if rule.action == "deny" {
                            denies.push(rule.id.clone());
                        } else {
                            surviving.push(rule.id.clone());
                        }
                    }
                }
                let shadowed = if source_type == "rule"
                    && winning_rule
                        .as_deref()
                        .is_some_and(|id| denies.iter().any(|d| d == id))
                {
                    surviving.clone()
                } else if (source_type == "rule" || source_type == "model")
                    && winning_rule.is_some()
                {
                    let win = winning_rule.as_deref().unwrap();
                    match surviving.iter().position(|id| id == win) {
                        Some(pos) => surviving[pos + 1..].to_vec(),
                        None => Vec::new(),
                    }
                } else {
                    Vec::new()
                };
                (Value::text(&kind), norm, denies, surviving, shadowed)
            }
            (Some(validated), None) => {
                let kind = validated
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let norm = normalized_fields(validated, &kind);
                (Value::text(&kind), norm, Vec::new(), Vec::new(), Vec::new())
            }
            (None, _) => (Value::Null, Value::Null, Vec::new(), Vec::new(), Vec::new()),
        };

    let winning_stage = match source_type {
        "malformed" => "malformed",
        "policy error" => "policy_error",
        "default" => "default",
        "model" => "model",
        "rule" => {
            if winning_rule
                .as_deref()
                .is_some_and(|id| deny_matches.iter().any(|d| d == id))
            {
                "deny_rule"
            } else {
                "rule"
            }
        }
        _ => "default",
    };

    Value::obj(vec![
        ("format", Value::text(EXPLAIN_FORMAT)),
        ("decision", decision),
        ("winning_stage", Value::text(winning_stage)),
        ("call_kind", call_kind),
        ("interpreter", Value::Bool(interpreter)),
        ("normalized", normalized),
        (
            "deny_matches",
            Value::Array(deny_matches.into_iter().map(Value::Str).collect()),
        ),
        (
            "surviving_matches",
            Value::Array(surviving_matches.into_iter().map(Value::Str).collect()),
        ),
        (
            "shadowed_rules",
            Value::Array(shadowed_rules.into_iter().map(Value::Str).collect()),
        ),
    ])
}

/// Format an `ironpost-explain/1` report into clean human-readable terminal text.
pub fn format_explain_pretty(report: &Value) -> String {
    let decision = report.get("decision");
    let outcome = decision
        .and_then(|d| d.get("decision"))
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let stage = report
        .get("winning_stage")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let kind = report
        .get("call_kind")
        .and_then(Value::as_str)
        .unwrap_or("malformed");
    let interpreter = report
        .get("interpreter")
        .and_then(|v| match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        })
        .unwrap_or(false);
    let source = decision.and_then(|d| d.get("source"));
    let source_type = source
        .and_then(|s| s.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let source_rule = source.and_then(|s| s.get("rule")).and_then(Value::as_str);
    let reason = decision
        .and_then(|d| d.get("reason"))
        .and_then(Value::as_str);
    let call_digest = decision
        .and_then(|d| d.get("call_digest"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let mut lines = Vec::new();
    let rule_label = match source_rule {
        Some(r) => format!("{source_type} ({r})"),
        None => source_type.to_string(),
    };
    lines.push(format!(
        "decision   {outcome}  [stage {stage}, source {rule_label}]"
    ));
    lines.push(format!("call_kind  {kind}  interpreter={interpreter}"));
    if let Some(reason) = reason {
        lines.push(format!("reason     {reason}"));
    }
    if let Some(norm) = report.get("normalized").and_then(Value::as_object) {
        let mut parts = Vec::new();
        for (k, v) in norm {
            let rendered = match v {
                Value::Str(s) => s.clone(),
                Value::Int(i) => i.clone(),
                _ => continue,
            };
            parts.push(format!("{k}={rendered}"));
        }
        if !parts.is_empty() {
            lines.push(format!("normalized {}", parts.join(" ")));
        }
    }
    if let Some(rewritten) = decision
        .and_then(|d| d.get("rewritten_call"))
        .filter(|v| !matches!(v, Value::Null))
    {
        let text = String::from_utf8(crate::canonical(rewritten)).unwrap_or_default();
        lines.push(format!("rewritten  {text}"));
    }
    if let Some(model) = decision.and_then(|d| d.get("model")) {
        let model_name = model.get("model").and_then(Value::as_str).unwrap_or("");
        let verdict = model
            .get("verdict")
            .and_then(Value::as_str)
            .unwrap_or("none");
        let fallback = model.get("fallback").and_then(Value::as_str).unwrap_or("");
        let failure = model.get("failure").and_then(Value::as_str);
        let conf = model.get("confidence").and_then(|v| match v {
            Value::Float(f) => Some(format!("{f:.2}")),
            _ => None,
        });
        let risk = model.get("risk_score").and_then(|v| match v {
            Value::Float(f) => Some(format!("{f:.1}")),
            _ => None,
        });
        let mut detail = format!("model      {model_name} verdict={verdict}");
        if let Some(c) = conf {
            detail.push_str(&format!(" conf={c}"));
        }
        if let Some(r) = risk {
            detail.push_str(&format!(" risk={r}"));
        }
        detail.push_str(&format!(" fallback={fallback}"));
        if let Some(f) = failure {
            detail.push_str(&format!(" failure={f}"));
        }
        lines.push(detail);
    }
    let join_list = |key: &str| -> String {
        let items: Vec<&str> = report
            .get(key)
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if items.is_empty() {
            "none".to_string()
        } else {
            items.join(", ")
        }
    };
    lines.push(format!("denies     {}", join_list("deny_matches")));
    lines.push(format!("surviving  {}", join_list("surviving_matches")));
    lines.push(format!("shadowed   {}", join_list("shadowed_rules")));
    lines.push(format!("digest     {call_digest}"));
    lines.join("\n")
}
