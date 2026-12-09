# 60-Second Quickstart

Verify `ironpost` locally in under a minute using the bundled coding-agent policy and sample calls.

## 1. Install and clone starter assets

```sh
cargo install ironpost
ironpost --version
git clone https://github.com/david-engelmann/ironpost.git
cd ironpost
```

## 2. Validate a policy document

Run `ironpost validate` against the starter policy to confirm zero lint warnings and view rule counts across shell, file, and network kinds.

```sh
ironpost validate --policy examples/policies/coding_agent_policy.json
```

## 3. Explain a call without writing logs

Run `ironpost explain --pretty` to inspect how `normpath` collapses parent traversal segments (`..`) and see which deny rule preempted a permissive workspace rule.

```sh
ironpost explain --policy examples/policies/coding_agent_policy.json --pretty <<'JSON'
{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}
JSON
```

## 4. Evaluate and append to a locked audit log

Run `ironpost check` to write an atomic decision record to `audit.jsonl`, then verify the entire log line by line with `ironpost log`.

```sh
ironpost check --policy examples/policies/coding_agent_policy.json --log audit.jsonl <<'JSON'
{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/report.txt"}
JSON
ironpost log --log audit.jsonl
```
