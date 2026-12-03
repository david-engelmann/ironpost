# Ironpost Operator Handbook

Ironpost (`v0.3.0`) is a deterministic local tool-call firewall for autonomous agents, shipped as a Rust library, a single-binary CLI, and an `abi3` Python binding.

A harness hands `ironpost` a `ironpost-policy/1` policy and one structured `ironpost-call/1` call record (`shell`, `file`, or `network`). Ironpost evaluates the call in a fixed five-stage order where `deny` rules always preempt `allow`, `rewrite`, and `judge`, appends the resulting `ironpost-decision/1` or `ironpost-decision/2` record to a locked JSON Lines audit log, and executes nothing itself.

## Install in one command

```sh
cargo install ironpost
pip install ironpost
cargo binstall ironpost
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ironpost/v0.3.0/install.sh | sh
```

## Quick links

- [Operator Guide](./guide.md) for policy authoring, `path` and `path2` traversal protection, `rewrite` staging, and System One referrals.
- [Architecture and Guarantees](./architecture.md) for fixed evaluation order, fail-closed policy errors, and referral threshold rules.
- [Wire Formats and CLI Reference](./formats.md) for wire schemas, permanent `ironpost-*/1-2` format identifiers, and CLI usage.
- [Shell Completions and Defense-in-Depth Integration](./integration.md) for `ironpost completions` and composition with `arvin`, `nightlatch`, and `mayflybox`.
- [Security Model and Verification](./security.md) for archive checksum verification and private disclosure.
