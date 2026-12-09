# MCP Server and AI Client Plugins

Ironpost ships a native stdio JSON-RPC 2.0 Model Context Protocol server (`ironpost mcp`), copy-ready client config generation (`ironpost mcp-config`), multi-client plugin manifests, and an Agent Skill (`skills/ironpost/SKILL.md`).

## Read-only MCP tool surface

All five MCP tools execute strictly locally with zero process execution and zero network access, enforcing a one-mebibyte maximum line length on stdin.

| Tool | Inputs | Behaviour |
| --- | --- | --- |
| `validate_policy` | `policy` JSON object or string | Returns canonical `ironpost-policy-summary/1` and lint warnings |
| `explain_call` | `policy` and `call` | Runs dry-run `explain` without opening or writing any audit log |
| `check_call` | `policy`, `call`, optional `log_path` | Evaluates in-memory or appends only when `log_path` is provided |
| `verify_log` | `log_path` | Reads and validates every JSONL entry from line 1 |
| `audit_log` | `log_path`, `sample` | Returns risk-ranked audit sample (`ironpost-audit/1`) |

## Installing in Claude Code, Codex, and Cursor

Install directly as a plugin or print the client-specific JSON configuration snippet.

```sh
ironpost mcp-config claude-code
ironpost mcp-config claude-desktop
ironpost mcp-config codex
ironpost mcp-config cursor
```

## Standalone harness hooks

For deterministic tool interception outside MCP, copy [examples/hooks/claude_code_pretooluse.py](../../examples/hooks/claude_code_pretooluse.py) or [examples/hooks/python_tool_loop.py](../../examples/hooks/python_tool_loop.py) into your harness configuration. Both enforce fail-closed denial on malformed inputs and translate `rewrite` outcomes into native `updatedInput` objects.
