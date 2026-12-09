# MCP Server and AI Client Plugins

Ironpost ships a local stdio JSON-RPC 2.0 Model Context Protocol server (`ironpost mcp`), copy-ready client config generation (`ironpost mcp-config`), multi-client plugin manifests, and an Agent Skill (`skills/ironpost/SKILL.md`). Every MCP call runs locally with zero process execution and zero network access, enforcing a one-mebibyte maximum request line length on stdin.

## MCP tool surface

Four inspection tools (`validate_policy`, `explain_call`, `verify_log`, `audit_log`) are strictly read-only (`readOnlyHint` set to `true`), while `check_call` evaluates a call and appends the delivered decision to the required `log_path` under an exclusive file lock (`readOnlyHint` set to `false`).

| Tool | Inputs | Behaviour |
| --- | --- | --- |
| `validate_policy` | `policy` JSON object or string | Read-only check returning canonical `ironpost-policy-summary/1` and lint warnings |
| `explain_call` | `policy`, `call`, optional `at` | Dry-run `explain` without opening or writing any audit log |
| `check_call` | `policy`, `call`, `log_path`, `at` | Evaluates the call and appends the decision to `log_path` |
| `verify_log` | `log_path` | Reads and strictly validates every JSONL entry from line 1 |
| `audit_log` | `log_path`, `sample` | Returns risk-ranked audit sample (`ironpost-audit/1`) |

## Installing in Claude Code, Codex, and Cursor

Install directly as a plugin or print the client-specific config snippet (JSON for `claude-code`, `claude-desktop`, and `cursor`, or TOML for `codex`).

```sh
ironpost mcp-config claude-code
ironpost mcp-config claude-desktop
ironpost mcp-config codex
ironpost mcp-config cursor
```

## Harness hooks and Python dispatch examples

For deterministic tool interception outside MCP, adapt [`examples/hooks/claude_code_pretooluse.py`](https://github.com/david-engelmann/ironpost/blob/main/examples/hooks/claude_code_pretooluse.py) as a standalone Claude Code `PreToolUse` hook enforcing fail-closed denial and native `updatedInput` rewrites, or see [`examples/hooks/python_tool_loop.py`](https://github.com/david-engelmann/ironpost/blob/main/examples/hooks/python_tool_loop.py) for an in-process Python dispatcher wrapping tool execution with `ironpost.check`.
