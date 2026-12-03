# Architecture and Guarantees

## Fixed evaluation sequence

Ironpost evaluates every call through a strict sequence defined by `CONTRACT.md` so permissive rules can never shadow safety blocks.

1. **`strict_parse` caller gate** rejects invalid JSON or duplicate object keys at any nesting depth (`exit 2` on the CLI, `CallerError` in Python) before any decision is formed.
2. **Call schema validation** verifies `ironpost-call/1` fields for `shell`, `file`, or `network` and denies malformed records immediately (`source.type = "malformed"`).
3. **Fail-closed policy validation** denies every schema-valid call (`source.type = "policy error"`) if the policy file cannot be read, parsed, or validated.
4. **Deny rules first** evaluates every matching `deny` rule in policy order before inspecting any permissive rule.
5. **Surviving `allow`, `rewrite`, and `judge` rules** run in policy order, followed by the policy `default` (`allow` or `deny`) if no rule matched.

## Calibrated System One referral envelope

When a `judge` rule matches, Ironpost assembles a canonical consultation request embedding the calibrated denial and boundary doctrine of `EXHIBIT.md`. Any transport error, timeout (bounded at 30 seconds on the CLI), malformed reply, or verdict probability below `judgment.threshold` never allows the call, resolving to `escalate` when `judgment.escalation` is `queue` or `deny` when `none`.
