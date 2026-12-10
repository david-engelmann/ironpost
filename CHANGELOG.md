# Changelog

All notable changes to ironpost are recorded in this file.

## 0.4.1 on 2026-12-10

- Published the Homebrew formula tap under `david-engelmann/homebrew-tap` and wired `.github/workflows/homebrew-tap.yml` to update `Formula/ironpost.rb` automatically on release publication.
- Switched Linux release binaries to `cargo-zigbuild` targeting GNU libc `2.28` (`debian:12`, `rockylinux:9`, `amazonlinux:2023`, and `ubuntu:22.04`), added `SHA256SUMS.txt` hashing for Python wheels and sdist alongside binary archives, and added OpenGraph social metadata to the operator handbook plus the TLS transport note in `SECURITY.md`.

## 0.4.0 on 2026-12-09

- Hardened supply-chain hygiene with `deny.toml`, Dependabot, `CODE_OF_CONDUCT.md`, Node-24 SHA-pinned workflows across all four GitHub Actions definitions, dual-architecture macOS release builds with provenance attestations, SHA-256 verifying `install.ps1` and Homebrew formula tooling, and deterministic benchmarks under `examples/bench.rs` (`PC-41`).
- Added deterministic policy validation summaries and read-only call explanation (`ironpost validate`, `ironpost explain`, library `validate_policy_summary` / `explain`, and Python binding parity) surfacing shadowed permissive rules, missing traversal guards, and path normalization without writing to audit logs (`PC-42`).
- Added local stdio MCP server (`ironpost mcp`, with read-only `validate_policy`, `explain_call`, `verify_log`, and `audit_log` plus logged `check_call`), `ironpost mcp-config` generator, Agent Skill (`skills/ironpost/SKILL.md`), multi-client plugin manifests for Claude Code, Codex, and Cursor passing Hashgraph Online `plugin-scan` at `100/100`, and standalone harness hook recipes (`examples/hooks/`) (`PC-43`).
- Enabled `wasm32-unknown-unknown` library compilation alongside an unpublished zero-server WebAssembly browser playground (`playground/`) staged cleanly alongside the GitHub Pages handbook (`PC-44`).
- Shipped deterministic brand visual assets and a real CLI terminal recording (`scripts/media/render_assets.py`, `docs/media/demo.gif`, `docs/media/social-card-dark.png`), an editorial storefront `README.md`, and the 12-chapter `mdBook` operator handbook (`PC-45`).

## 0.3.0 on 2026-12-03

- The project is renamed to ironpost throughout, covering the crate, the binding crate, the binary, the Python package and its native module, and the call, policy, decision, and audit format tags. A call carrying an earlier format tag is denied as malformed, an audit log written under the earlier tags is refused as corrupt, and call digests recorded before the rename differ from the digests this build computes, because the format tag is part of every hashed call. This is deliberate, and no compatibility path is kept. The release entries below are written with the current names, and the releases they describe shipped the identifiers that were current when they were cut.
- Isolated the internal Unicode scanner into unpublished workspace crate `crates/codepoint_scan` so bare `cargo install ironpost` and `cargo install --path .` install the single `ironpost` binary (`PC-40`).
- Added top-level `ironpost completions {bash,zsh,fish,powershell}`, `cargo-binstall` metadata, and a checksum-verifying POSIX `install.sh` paired with `SHA256SUMS.txt` release aggregation and Crates.io + PyPI OIDC trusted publishing (`PC-40`).
- Shipped adaptive light/dark SVGs (`hero.svg`, `architecture.svg`, `safety-stack.svg`, `social-card.svg`), a searchable `mdBook` operator handbook (`book/` + `.github/workflows/docs.yml`), and browseable `docs/README.md` and `examples/README.md` indexes (`PC-40`).

## 0.2.1 on 2026-12-02

- README Status sentence brought to the full contract range, stating obligations `PC-1` through `PC-39` including the operator guide and visual asset obligations landed after the 0.2.0 sentence was written, under `PC-38` and `PC-39`.
- Queued perfection findings drained across the setup, reader, and binding surfaces, with the workflow and scanner parity pins extended over the release and portability seats they name.
- Version parity restated at `0.2.1` across the Cargo manifests, the Python package, and the release seats, with a contract patch note recording that the `PC-37` figures stand superseded at the new version while the parity rule stands unchanged.

## 0.2.0 on 2026-11-26

- Default decision model advanced to `jev-1.14.0` with optional `judgment.model` defaulting in `ironpost-policy/1` while keeping all 258 recorded `jev-1.13.0` judgment fixtures untouched under `PC-35`.
- First-class provider wire codecs and `JUDGE_MODELS` support added across TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3`, `pplx-decider-latest`, `pplx-decider-flash-v1.3`, `pplx-decider-flash-latest`), and Cloudflare (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash`), plus standalone HTTPS helper `examples/decision_judge.py`.
- Destination `path2` matching (`exact`, `prefix`, `glob`) over raw and lexically normalized destination paths on `move` file calls, plus top-level `-V` and `--version` command line flags under `PC-36`.
- Cross-platform lock identity, stack-safe deep Python value conversion, and portability CI across Linux, macOS, and Windows, with PyO3 `0.30` `abi3-py39` bindings, PEP 561 `py.typed` and `__init__.pyi` type stubs, and automated `v0.2.0` release workflows under `PC-37`.

## 0.1.0 on 2026-11-15

- Deterministic tool-call decision gate over `ironpost-policy/1` and `ironpost-call/1` across shell, file, and network calls, with fixed evaluation order, rewrites, canonical digests, and locked append-only audit logging (`PC-1` through `PC-12`).
- Decision model referral (`ironpost-decision/2`), confidence threshold combination, five failure classes, risk-scored sampling audit (`ironpost-audit/1`), and calibrated denial doctrine (`PC-13` through `PC-34`).
