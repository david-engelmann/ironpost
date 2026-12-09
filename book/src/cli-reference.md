# CLI Reference

Every `ironpost` subcommand follows predictable JSON output and documented exit status contracts (`0` for allow, rewrite, or success, `1` for deny, escalate, or validation refusal, and `2` for bad caller arguments, missing files, duplicate JSON keys, or torn log reads).

## Subcommands

| Subcommand | Purpose | Key flags |
| --- | --- | --- |
| `check` | Evaluate one call, append to locked audit log, print decision | `--policy`, `--log`, `--judge`, optional `CALL` file or stdin |
| `validate` | Output canonical policy summary and lint warnings (`ironpost-policy-summary/1`) | `--policy` |
| `explain` | Dry-run evaluation showing stage, normalization, and shadowed rules (`ironpost-explain/1`) | `--policy`, `--judge`, `--pretty`, optional `CALL` |
| `log` | Validate and stream every record in an audit log from start to finish | `--log` |
| `audit` | Sample highest-risk model-referred `allow` decisions (`ironpost-audit/1`) | `--log`, `--sample` |
| `mcp` | Serve local JSON-RPC 2.0 MCP tools over stdio (zero calls executed) | none |
| `mcp-config` | Emit copy-ready MCP config (`claude-code`, `claude-desktop`, `cursor` JSON, `codex` TOML) | client name |
| `completions` | Generate shell completion scripts (`bash`, `zsh`, `fish`, `powershell`) | shell name |

## Top-level version flags

Running `ironpost -V` or `ironpost --version` with no extra arguments prints `ironpost 0.4.0` on standard output and exits `0`.
