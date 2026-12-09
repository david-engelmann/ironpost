---
name: ironpost
description: Gate proposed shell, file, and network tool calls against a declarative ironpost-policy/1 policy, validate policies for traversal hazards, explain which rule wins or gets shadowed, and audit JSONL decision logs. Use when authoring tool-call safety rules, dry-running a proposed command or file move, or wiring a pre-tool-use guard.
---

# ironpost

`ironpost` is a deterministic local tool-call firewall. It evaluates one `ironpost-call/1` record (`shell`, `file`, or `network`) against one `ironpost-policy/1` policy in a fixed five-stage order where `deny` rules always preempt `allow`, `rewrite`, and `judge`, appends every delivered decision to a JSON Lines audit log, and executes nothing itself.

## Requirements

Check that the `ironpost` binary is on `PATH`.

```sh
ironpost --version
```

If missing, install from Crates.io (`cargo install ironpost --locked`) or via `install.sh`.

## Validate a policy

Run `validate` before deploying a policy to catch syntax errors, duplicate rule ids, or workspace prefix `allow` and `rewrite` rules that lack `..` traversal deny guards.

```sh
ironpost validate --policy examples/policies/coding_agent_policy.json
```

The command prints an `ironpost-policy-summary/1` JSON report on standard output and exits `0` when valid, `1` on policy error, or `2` on unreadable or malformed JSON.

## Dry-run and explain a proposed call

Use `explain` to trace how a proposed call is evaluated without writing any audit log.

```sh
ironpost explain --pretty --policy examples/policies/coding_agent_policy.json tests/fixtures/call-shell-deny.json
```

The explanation shows `winning_stage`, raw and `normpath` forms for `path` and `path2`, matching `deny_matches`, and any permissive rules in `shadowed_rules` preempted by a deny rule.

## Gate a call and verify or sample the audit log

```sh
ironpost check --policy examples/policies/coding_agent_policy.json --log audit.jsonl call.json
ironpost log --log audit.jsonl
ironpost audit --log audit.jsonl --sample 10
```

`check` exits `0` on `allow` or `rewrite`, `1` on `deny` or `escalate`, and `2` on caller or audit log write failure.

## MCP tools

When running through `ironpost mcp`, five tools are exposed over JSON-RPC 2.0 stdio.

- `validate_policy` checks an `ironpost-policy/1` document and reports rule counts and lint warnings.
- `explain_call` evaluates one call read-only and returns `ironpost-explain/1`.
- `check_call` evaluates one call, appends to `log_path`, and returns `ironpost-decision/1` or `ironpost-decision/2`.
- `verify_log` validates every line of `log_path`.
- `audit_log` returns an `ironpost-audit/1` risk-ranked sample of allowed model referrals.
