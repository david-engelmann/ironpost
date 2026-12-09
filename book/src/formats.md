# Wire Formats and Schema

## Permanent wire format identifiers

Ironpost preserves the `ironpost-*` wire format tags permanently so policies, call records, audit logs, and recorded judgment corpora remain byte-for-byte compatible across versions.

| Document | `"format"` value | Purpose |
| --- | --- | --- |
| Policy | `ironpost-policy/1` | Default verdict, optional `judgment` config, and ordered rule list |
| Call | `ironpost-call/1` | Proposed `shell`, `file`, or `network` tool call |
| Rule or default decision | `ironpost-decision/1` | Deterministic decision record with canonical `sha256` `call_digest` |
| Judged decision | `ironpost-decision/2` | Model-referred decision adding `model`, `probabilities`, `risk_score`, and `request_digest` |
| Audit sample report | `ironpost-audit/1` | Line counts and highest-risk allowed referrals returned by `ironpost audit` |
| Policy validation summary | `ironpost-policy-summary/1` | Deterministic rule counts and authoring lint warnings from `validate` |
| Dry-run explanation | `ironpost-explain/1` | Read-only winning stage, normalized fields, and shadowed rules from `explain` |

See the [CLI Reference](./cli-reference.md) for all subcommand flags and exit status codes (`0`, `1`, `2`), and use `IronpostError` (`CallerError`, `LogAppendError`, `LogCorruptionError`) for structured error handling in Python.
