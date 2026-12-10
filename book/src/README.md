# Ironpost Operator Handbook

Ironpost (`v0.4.1`) is a deterministic local tool-call firewall for autonomous agents, shipped as a Rust library, a single-binary CLI, an `abi3` Python binding, a local stdio MCP server, and a live zero-server WebAssembly playground.

A harness hands `ironpost` an `ironpost-policy/1` policy and one structured `ironpost-call/1` call record (`shell`, `file`, or `network`). Ironpost evaluates the call in a fixed five-stage order where `deny` rules always preempt `allow`, `rewrite`, and `judge`, appends the resulting `ironpost-decision/1` or `ironpost-decision/2` record to a locked JSON Lines audit log, and executes nothing itself.

## Install in one command

```sh
cargo install ironpost
pip install ironpost
cargo binstall ironpost
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ironpost/v0.4.1/install.sh | sh
```

## Quick links

- [60-Second Quickstart](./quickstart.md) to validate a policy, explain a blocked call, and verify an audit log locally.
- [Operator Guide](./guide.md) for policy authoring, `path` and `path2` traversal protection, `rewrite` staging, and System One referrals.
- [Architecture and Guarantees](./architecture.md) for fixed evaluation order, fail-closed policy errors, and referral threshold rules.
- [CLI Reference](./cli-reference.md) covering `check`, `validate`, `explain`, `log`, `audit`, `mcp`, `mcp-config`, and `completions`.
- [MCP Server and AI Client Plugins](./mcp-and-plugins.md) for Claude Code, Codex, and Cursor setup.
- [Zero-Server WASM Policy Playground](./playground.md) or open [the hosted WASM playground](https://david-engelmann.github.io/ironpost/playground/) live in your browser.
- [Benchmarks and Performance](./benchmarks.md) for exact measured latency and throughput.
- [Security Model and Verification](./security.md) for archive checksum verification and private disclosure.
