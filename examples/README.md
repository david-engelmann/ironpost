# Ironpost Examples

Every walkthrough in this directory runs offline inside a temporary directory cleaned up on exit and uses the starter coding-agent policy at [policies/coding_agent_policy.json](policies/coding_agent_policy.json).

## 1. Rust library quickstart (`quickstart.rs`)

Loads `policies/coding_agent_policy.json`, evaluates an allowed workspace read, a staged file write `rewrite`, a `move` into `/etc` blocked by `path2` normalization, and an open shell call referred to an offline `jev-1.14.0` transport, then verifies `read_log` and risk-ranked `audit_log` sampling.

```sh
cargo run -q --example quickstart
```

```text
1. workspace read -> allow
2. output write -> rewrite (/work/staging/out.txt)
3. move into /etc -> deny (deny-move-into-etc)
4. shell cargo test -> model allow (jev-1.14.0)
5. audit log verified (4 entries, 1 risk-ranked sample)
```

## 2. Python CLI gate walkthrough (`agent_gate.py`)

Invokes the `ironpost` CLI binary over allowed, rewritten, denied, and offline-judged calls, then validates the JSON Lines log with `ironpost log` and samples risk-scored allows with `ironpost audit`.

```sh
cargo build -q --bin ironpost
python3 examples/agent_gate.py
```

```text
1. read /work/README.md -> allow
2. write /work/out/patch.diff -> rewrite /work/staging/out.txt
3. move -> /etc/hosts -> deny deny-move-into-etc
4. shell git status -> allow (jev-1.14.0)
5. audit sample returned 1 scored allow
```

## 3. Starter policy template (`policies/coding_agent_policy.json`)

Deny-by-default `ironpost-policy/1` template blocking destructive shell commands, `..` traversal on `path` and `path2`, SSH and cloud credential reads, and moves into `/etc/`, while allowing workspace reads, staging writes under `/work/out/`, and referring open shell calls to `jev-1.14.0`.

## 4. Standalone System One HTTPS judge (`decision_judge.py`)

Standard-library Python adapter connecting `ironpost check --judge` to TypeSafe, Google, OpenAI, Perplexity, or Cloudflare decision endpoints.

```sh
TYPESAFE_API_KEY='SYNTHETIC-TEST-VALUE-key' \
  ironpost check \
  --policy examples/policies/coding_agent_policy.json \
  --log audit.jsonl \
  --judge "python3 examples/decision_judge.py --provider typesafe" \
  call.json
```
