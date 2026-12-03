# Wire Formats and CLI Reference

## Permanent wire format identifiers

Ironpost preserves the `ironpost-*` wire format tags permanently so policies, call records, audit logs, and recorded judgment corpora remain byte-for-byte compatible across versions.

| Document | `"format"` value | Purpose |
| --- | --- | --- |
| Policy | `ironpost-policy/1` | Default verdict, optional `judgment` config, and ordered rule list |
| Call | `ironpost-call/1` | Proposed `shell`, `file`, or `network` tool call |
| Rule or default decision | `ironpost-decision/1` | Deterministic decision record with canonical `sha256` `call_digest` |
| Judged decision | `ironpost-decision/2` | Model-referred decision adding `model`, `probabilities`, `risk_score`, and `request_digest` |
| Audit sample report | `ironpost-audit/1` | Line counts and highest-risk allowed referrals returned by `ironpost audit` |

## CLI subcommands and exit codes

```sh
ironpost --version
ironpost completions <bash|zsh|fish|powershell>
ironpost check --policy <policy.json> --log <audit.jsonl> [--judge <cmd>] <call.json>
ironpost log --log <audit.jsonl>
ironpost audit --log <audit.jsonl> --sample <n>
```

- `check` exits `0` on `allow` or `rewrite`, `1` on `deny` or `escalate`, and `2` on caller usage, unparseable call JSON, or audit write failure.
- In Python, `ironpost` exports `IronpostError` and its subclasses `CallerError`, `LogAppendError`, and `LogCorruptionError` for structured error handling.
