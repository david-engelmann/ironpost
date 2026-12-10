# Security Model and Verification

## Release archive verification

```sh
curl -fsSLO https://github.com/david-engelmann/ironpost/releases/download/v0.4.1/ironpost-v0.4.1-x86_64-unknown-linux-gnu.tar.gz
curl -fsSLO https://github.com/david-engelmann/ironpost/releases/download/v0.4.1/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

## Operational boundaries

- Always pair prefix-based `allow` or `rewrite` file rules with explicit `deny` rules blocking `..` path traversal segments on both `path` and `path2` (as verified by `ironpost validate` and modeled in `examples/policies/coding_agent_policy.json`).
- Note that `--judge CMD` executes `CMD` through the host shell (`sh -c` on Unix, `cmd /C` on Windows) so operator-supplied arguments work cleanly, meaning `--judge` strings must come only from trusted operator configuration and never from untrusted agent input.
- The `ironpost mcp` server runs strictly locally with zero call execution and zero network access (`validate_policy`, `explain_call`, `verify_log`, and `audit_log` are read-only while `check_call` appends decisions to `log_path` under an exclusive lock) and enforces a one-mebibyte maximum request line limit.
- Report suspected vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/ironpost/security/advisories/new).

## Privacy Notice

Ironpost runs completely locally on the caller machine, collects no telemetry, sends no network requests from its core library or MCP server, and writes audit records only to the local JSONL log path configured by the operator. When the browser WebAssembly playground is used, all policy evaluation runs client-side inside WebAssembly with zero server calls.

## Terms of Use

Ironpost is licensed under the MIT License ([LICENSE](https://github.com/david-engelmann/ironpost/blob/main/LICENSE)) and executes zero tool calls itself. Operators remain responsible for wiring allowed, rewritten, denied, or escalated decisions into their execution environment.
