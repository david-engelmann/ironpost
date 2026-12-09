# CLI Reference

Every `ironpost` subcommand prints structured output and follows strict exit status semantics. For `check`, `allow` and `rewrite` exit `0`, `deny`, `escalate`, missing or invalid policies, and malformed call payloads exit `1`, while bad CLI arguments, unreadable call inputs, duplicate keys on strict call parsing, or failed audit log writes exit `2`. For `validate`, valid policies exit `0`, invalid policies exit `1`, and bad arguments or unreadable JSON exit `2`. For `log` and `audit`, clean logs exit `0`, corrupt log lines or wrong format records exit `1` before printing any records, and missing logs or bad flags exit `2`.

## Subcommands

| Subcommand | Purpose | Key flags |
| --- | --- | --- |
| `check` | Evaluate one call, append to locked audit log, print decision | `--policy`, `--log`, `--judge`, optional `CALL` file or stdin |
| `validate` | Output canonical policy summary and lint warnings (`ironpost-policy-summary/1`) | `--policy` |
| `explain` | Dry-run evaluation showing stage, normalization, and shadowed rules (`ironpost-explain/1`) | `--policy`, `--judge`, `--pretty`, optional `CALL` |
| `log` | Strictly validate every line first, then print all records on clean logs | `--log` |
| `audit` | Sample highest-risk model-referred `allow` decisions (`ironpost-audit/1`) | `--log`, `--sample` |
| `mcp` | Serve local JSON-RPC 2.0 MCP tools over stdio (zero calls executed) | none |
| `mcp-config` | Emit copy-ready MCP config (`claude-code`, `claude-desktop`, `cursor` JSON, `codex` TOML) | client name |
| `completions` | Generate shell completion scripts (`bash`, `zsh`, `fish`, `powershell`) | shell name |

## Top-level version flags

Running `ironpost -V` or `ironpost --version` with no extra arguments prints `ironpost 0.4.0` on standard output and exits `0`.
