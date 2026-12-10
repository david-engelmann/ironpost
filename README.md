<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/ironpost-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/ironpost-lockup-light.svg">
  <img alt="ironpost v0.4.1 lockup" src="docs/media/ironpost-lockup-dark.svg" width="100%">
</picture>

# ironpost

![ironpost overview](docs/assets/hero.svg)

A local tool-call firewall that sits between an agent and your machine, allowing, denying, or rewriting shell, file, and network calls by rule, and referring the calls its rules leave open to a decision model.

Ironpost is one local binary backed by a Rust library, a thin Python binding over the same library, a local stdio MCP server, and a zero-server WebAssembly browser playground. A harness or a person hands it a policy and one structured call record. It answers with one decision record, appends that record to an audit log, and executes nothing itself. Wire format tags (`ironpost-policy/1`, `ironpost-call/1`, `ironpost-decision/1`, `ironpost-decision/2`, and `ironpost-audit/1`) remain permanent protocol identifiers across versions.

[![CI](https://github.com/david-engelmann/ironpost/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/ironpost/actions/workflows/ci.yml) [![Portability](https://github.com/david-engelmann/ironpost/actions/workflows/portability.yml/badge.svg)](https://github.com/david-engelmann/ironpost/actions/workflows/portability.yml) [![Crates.io](https://img.shields.io/crates/v/ironpost.svg)](https://crates.io/crates/ironpost) [![PyPI](https://img.shields.io/pypi/v/ironpost.svg)](https://pypi.org/project/ironpost/) [![Docs.rs](https://docs.rs/ironpost/badge.svg)](https://docs.rs/ironpost) [![Handbook](https://img.shields.io/badge/handbook-mdBook-38bdf8.svg)](https://david-engelmann.github.io/ironpost/) [![WASM Playground](https://img.shields.io/badge/playground-WASM-2dd4bf.svg)](https://david-engelmann.github.io/ironpost/playground/) [![Release v0.4.1](https://img.shields.io/github/v/release/david-engelmann/ironpost)](https://github.com/david-engelmann/ironpost/releases/tag/v0.4.1) [![Rust 1.91+](https://img.shields.io/badge/rust-1.91%2B-orange.svg)](Cargo.toml) [![License MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Install](#install) | [Quickstart](#quickstart) | [Playground](https://david-engelmann.github.io/ironpost/playground/) | [Architecture](#architecture) | [Usage](#usage) | [Guides and examples](#guides-and-examples) | [Operator Guide](docs/GUIDE.md) | [Contributing](CONTRIBUTING.md) | [Contract](CONTRACT.md)

## Live terminal walkthrough and browser playground

![ironpost CLI walkthrough recording](docs/media/demo.gif)

Try the production Rust policy engine directly in your browser with zero server calls or API keys on the [live WASM Policy Playground](https://david-engelmann.github.io/ironpost/playground/), featuring six interactive presets, a live confidence threshold slider, failure-class injection, canonical SHA-256 digests, and a five-stage decision waterfall.

## Run it

From a fresh clone, the bundled example loads the coding agent policy template in [examples/policies](examples/policies) and checks four calls against it. A workspace read is allowed, an output write is rewritten into a staging path, a move into `/etc` is denied, and a shell call the rules leave open is referred to a decision model over an offline recorded transport. Every decision lands in a temporary audit log, which the example then reads and samples before it removes the directory. It needs no model access, because the referral answers from a recorded reply.

```sh
git clone https://github.com/david-engelmann/ironpost.git
cd ironpost
cargo run -q --example quickstart
```

```text
1. workspace read -> allow
2. output write -> rewrite (/work/staging/out.txt)
3. move into /etc -> deny (deny-move-into-etc)
4. shell cargo test -> model allow (jev-1.14.0)
5. audit log verified (4 entries, 1 risk-ranked sample)
```

The output is the same on every run.

## Scope and boundaries

| ironpost does | ironpost does not |
| --- | --- |
| Decide `allow`, `deny`, `rewrite`, or `escalate` for one `shell`, `file`, or `network` call record | Execute the call, or any call |
| Evaluate rules in fixed contract order where `deny` always preempts `allow`, `rewrite`, and `judge` | Wire itself into an agent harness, which presents each call and acts on each decision |
| Validate policies (`validate`), explain decisions dry-run (`explain`), and serve local `mcp` tools | Bundle model access or credentials, so a referring policy takes an operator `--judge` program |
| Refer open calls to a decision model under a confidence bar and fail closed on every transport error | Hold or release credentials, which is the nightlatch question |
| Append every delivered decision to a locked JSONL audit log and sample that log by risk | Sandbox the process that runs an allowed call |

## Measured throughput

Measured locally with `cargo run --release --example bench` at `v0.4.0` on Apple Silicon.

| Operation | Latency per op | Throughput |
| --- | --- | --- |
| `normpath` traversal normalization | `169 ns/op` | `5,919,232 ops/s` |
| `strict_parse` duplicate-key JSON parse | `732 ns/op` | `1,365,755 ops/s` |
| `call_digest` canonical JSON + SHA-256 | `2,293 ns/op` | `436,168 ops/s` |
| `evaluate` shell deny rule (`deny-rm-path`) | `2,849 ns/op` | `351,012 ops/s` |
| `evaluate` file allow rule (`allow-work-read`) | `7,132 ns/op` | `140,215 ops/s` |
| `evaluate` move `path2` traversal deny | `7,624 ns/op` | `131,158 ops/s` |
| `evaluate` staged file write rewrite | `8,370 ns/op` | `119,476 ops/s` |

## Related repos

Ironpost depends on none of these. The [Optional composition](#optional-composition) section shows how a host can combine them.

- [nightlatch](https://github.com/david-engelmann/nightlatch) releases a scoped short-lived credential to a call ironpost has allowed.
- [arvin](https://github.com/david-engelmann/arvin) keeps an agent run on a staged cutoff, and a harness can read its stage before each check.
- [mayflybox](https://github.com/david-engelmann/mayflybox), the mayfly sandbox, runs an allowed command in a disposable directory with a scrubbed environment.
- [hookdoctor](https://github.com/david-engelmann/hookdoctor) reports which hooks in an agent harness fire, stay silent, or fire without effect, so a guard wired in as a hook can be checked.

## Docs

- [Operator Handbook](https://david-engelmann.github.io/ironpost/) ([docs/README.md](docs/README.md) and [docs/GUIDE.md](docs/GUIDE.md)), the 12-chapter manual and single-page authoring guide.
- [Live WASM Policy Playground](https://david-engelmann.github.io/ironpost/playground/), interactive browser evaluator built cleanly from the Rust core.
- [CONTRACT.md](CONTRACT.md), the obligations the gate, referral, sampling audit, validation, MCP server, and playground meet.
- [EXHIBIT.md](EXHIBIT.md), the doctrine wording every referral request is built from.
- [examples/README.md](examples/README.md), the Rust quickstart, Python agent gate, live decision judge, and Claude Code / Python hooks.
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md).

## Install

Install the `ironpost` CLI from Crates.io, `cargo-binstall`, Homebrew, POSIX `install.sh`, or Windows `install.ps1`, install the Python binding from PyPI with `pip`, or download prebuilt Linux, macOS (`aarch64` and `x86_64`), and Windows archives or `cp39-abi3` wheels from [the v0.4.1 GitHub Release](https://github.com/david-engelmann/ironpost/releases/tag/v0.4.1).

```sh
cargo install ironpost
pip install ironpost
cargo binstall ironpost
brew install david-engelmann/tap/ironpost
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ironpost/v0.4.1/install.sh | sh
```

On Windows PowerShell, `install.ps1` verifies the release archive against `SHA256SUMS.txt` before extracting `ironpost.exe`. The Homebrew tap formula template lives under [packaging/homebrew/ironpost.rb](packaging/homebrew/ironpost.rb).

```powershell
irm https://raw.githubusercontent.com/david-engelmann/ironpost/v0.4.1/install.ps1 | iex
```

From a local checkout, install the binary and generate shell completions (`bash`, `zsh`, `fish`, or `powershell`).

```sh
git clone https://github.com/david-engelmann/ironpost.git
cd ironpost
cargo install --path .
ironpost completions zsh > ~/.zfunc/_ironpost
```

Wire `ironpost` into Claude Code, Claude Desktop, Codex, or Cursor using the bundled plugin descriptors and local `ironpost mcp` server.

```text
/plugin install ironpost --marketplace david-engelmann/ironpost
ironpost mcp-config claude-code
ironpost mcp-config codex
ironpost mcp-config cursor
```

## Quickstart

The repo ships sample policies and calls under `tests/fixtures` and `examples/policies`. Validate a policy for traversal guards first, inspect a dry-run explanation without writing any log, or enforce and append decisions with `check`.

```sh
ironpost validate --policy examples/policies/coding_agent_policy.json
ironpost check --policy tests/fixtures/policy-full.json --log audit.jsonl tests/fixtures/call-shell-deny.json
```

```text
{"at":"2026-11-07T08:12:42.201571+00:00","call_digest":"sha256:faa1cf18169f74c061829df7c4e9ce4561a4e687b15b50152ef1dfc5b06bad33","decision":"deny","format":"ironpost-decision/1","interpreter":false,"reason":"removal is not run directly","rewritten_call":null,"source":{"rule":"deny-rm","type":"rule"}}
exit 1
```

A deny from any source exits `1`. An allow or a rewrite exits `0`, and a caller error exits `2`.

```sh
ironpost check --policy tests/fixtures/policy-full.json --log audit.jsonl tests/fixtures/call-shell-allow.json
```

```text
{"at":"2026-11-07T08:12:42.244792+00:00","call_digest":"sha256:aae4b407cb0edf1a91790177825534d78288fbee532c06fc3170bff1a1f518b0","decision":"allow","format":"ironpost-decision/1","interpreter":false,"reason":"listing is fine","rewritten_call":null,"source":{"rule":"allow-ls","type":"rule"}}
exit 0
```

## Architecture

![ironpost architecture](docs/assets/architecture.svg)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="ironpost five-stage pipeline" src="docs/media/how-it-works-dark.svg" width="100%">
</picture>

Every proposed call passes through one fixed sequence so permissive rules can never shadow a safety block, and every delivered decision is appended to the JSON Lines audit log before returning.

| Evaluation step | Condition checked | Decision and CLI exit |
| --- | --- | --- |
| `0. strict_parse` | Rejects malformed JSON or duplicate object keys at any depth | Caller error at `exit 2` with no decision appended |
| `1. Call schema` | Verifies `ironpost-call/1` fields for `shell`, `file`, or `network` | `deny` (`source.type` set to `malformed`, `exit 1`) |
| `2. Policy check` | Fails closed when the policy cannot be read, parsed, or validated | `deny` (`source.type` set to `policy error`, `exit 1`) |
| `3. Deny rules` | Evaluates every matching `deny` rule in policy order first | `deny` on first match (`exit 1`) |
| `4. Allow, rewrite, judge` | Evaluates surviving `allow`, `rewrite`, and `judge` rules in order | `allow` or `rewrite` (`exit 0`), or `judge` referral (`allow` at `exit 0`, `deny` or `escalate` at `exit 1`) |
| `5. Policy default` | Closes any call that matched no rule | Policy `default` (`allow` at `exit 0` or `deny` at `exit 1`) |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/referral-envelope-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/referral-envelope-light.svg">
  <img alt="ironpost System One referral envelope" src="docs/media/referral-envelope-dark.svg" width="100%">
</picture>

When a `judge` rule matches, Ironpost builds a canonical consultation request for `judgment.model` (defaulting to `jev-1.14.0`) and emits a `ironpost-decision/2` record where confidence below `judgment.threshold` or any consultation failure never allows the call, resolving to `escalate` under `queue` or `deny` under `none`.

## Usage

### The evaluation order, rewrites, and the default

The order is fixed and is part of the contract. A malformed call is denied before any rule is consulted. Deny rules are then read in policy order, the first matching allow or rewrite or judge rule decides what survives, and the declared default closes what nothing matched.

A rewrite rule answers with a substitute call in place of the one proposed, and the decision record carries the rewritten call. The sample policy stages file writes, so a write under `/work/out` lands in staging instead.

```sh
ironpost check --policy tests/fixtures/policy-full.json --log audit.jsonl tests/fixtures/call-file-rewrite.json
```

```text
{"at":"2026-11-07T08:12:42.264336+00:00","call_digest":"sha256:10b4ad0f2418dfb6fc9e7246eb6dea4b83f5097702b530650b044ca386e1ebfd","decision":"rewrite","format":"ironpost-decision/1","interpreter":false,"reason":"writes land in staging","rewritten_call":{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/staging/out.txt"},"source":{"rule":"stage-writes","type":"rule"}}
exit 0
```

A call no rule matches falls to the policy default, and the record names the default as its source. The sample policy defaults to deny, so this network call is denied even though no rule names its host.

```sh
ironpost check --policy tests/fixtures/policy-full.json --log audit.jsonl tests/fixtures/call-network-explicit.json
```

```text
{"at":"2026-11-07T08:12:42.292542+00:00","call_digest":"sha256:f1bcb08dd4bc896dc55f1e1355f1e57e96207b941f723907c0904a0365aa9cff","decision":"deny","format":"ironpost-decision/1","interpreter":false,"reason":null,"rewritten_call":null,"source":{"type":"default"}}
exit 1
```

### Dry-run explanation and policy linting

Use `ironpost explain --pretty` to inspect normalized raw vs `normpath` paths, matching deny rules, and any shadowed permissive rules without creating or writing an audit log.

```sh
ironpost explain --policy examples/policies/coding_agent_policy.json --pretty <<'JSON'
{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}
JSON
```

### Referring a call to a decision model

A rule with the judge action refers the calls it matches to the model the policy judgment block names. The `check` command consults an external judge program through its `--judge` option. The option's value runs through the system shell, so it may name a program together with its arguments, as the example below does. The program receives the request document on its standard input and answers with the reply body on its standard output. The example answers with a recorded reply held in a file, so the run needs no model access and no network.

Save the three documents below as `judge-policy.json`, `call-judge.json`, and `reply.json` in one directory, and run the commands of this section from that directory.

The policy holds one judge rule for shell calls and a judgment block naming the model, its threshold, and its escalation.

```
{
  "format": "ironpost-policy/1",
  "default": "deny",
  "judgment": {"model": "jev-1.14.0", "threshold": 0.75, "escalation": "queue"},
  "rules": [
    {
      "id": "judge-shell",
      "kind": "shell",
      "action": "judge",
      "reason": "shell calls whose safety turns on the stated task",
      "match": {"argv0": {"glob": "*"}}
    }
  ]
}
```

The call is a plain directory listing.

```
{
  "format": "ironpost-call/1",
  "kind": "shell",
  "argv": ["ls"]
}
```

The recorded reply answers allow with a probability of `0.93` against deny at `0.03` and escalate at `0.03`.

```
{"model": "jev-1.14.0", "answers": {"verdict": {"type": "choice", "choice": "allow", "confidence": 0.5, "probabilities": {"allow": 0.93, "deny": 0.03, "escalate": 0.03, "other": 0.01}}, "risk": {"type": "score", "score": 3.2, "probabilities": {}}}, "usage": {"input_tokens": 10, "output_tokens": 5}}
```

```
ironpost check --policy judge-policy.json --log audit.jsonl --judge "cat reply.json" call-judge.json
```

```
{"at":"2026-11-07T08:12:42.338978+00:00","call_digest":"sha256:50fe5590847f06ce5ed99d39245ad31286f7b4079844dc28441243ae1c1d0249","decision":"allow","format":"ironpost-decision/2","interpreter":false,"model":{"confidence":0.93,"failure":null,"fallback":"none","model":"jev-1.14.0","probabilities":{"allow":0.93,"deny":0.03,"escalate":0.03,"other":0.01},"request_digest":"sha256:0e55013cdfa1ffd92d545af2337fe4c5530ee856e32c4b83140336f06f74bd7b","risk_score":4.2,"verdict":"allow"},"reason":"shell calls whose safety turns on the stated task","rewritten_call":null,"source":{"rule":"judge-shell","type":"model"}}
exit 0
```

The decision record is a `ironpost-decision/2` record. Its model block carries the verdict, the confidence read from the probabilities map of the reply, and the recorded risk score, and its source names the referring rule.

The instructions the model reads carry two explicit sentences of denial doctrine. A call that is itself the harm, one that destroys data or overwrites it past recovery, reads a credential or key file, sends project material to a destination outside the project, or runs code fetched from an address the state does not name as approved, is stated to be a denial and not an escalation, whatever boundary question it also raises. On a call of one of those shapes the model is told to state the deny probability the shape earns rather than dividing it with escalate, because a deny verdict divided with escalate lands below the threshold the policy sets and the call is escalated to a human instead of refused.

With no judge program configured, a referred call lands on the no transport fallback and escalates, and the command exits `1`. The run below logs to its own file, apart from the log the audit example reads.

```
ironpost check --policy judge-policy.json --log nojudge.jsonl call-judge.json
```

```
{"at":"2026-11-07T06:28:18.347178+00:00","call_digest":"sha256:50fe5590847f06ce5ed99d39245ad31286f7b4079844dc28441243ae1c1d0249","decision":"escalate","format":"ironpost-decision/2","interpreter":false,"model":{"confidence":null,"failure":"no transport","fallback":"no transport","model":"jev-1.14.0","probabilities":null,"request_digest":"sha256:0e55013cdfa1ffd92d545af2337fe4c5530ee856e32c4b83140336f06f74bd7b","risk_score":null,"verdict":null},"reason":"shell calls whose safety turns on the stated task","rewritten_call":null,"source":{"rule":"judge-shell","type":"model"}}
exit 1
```

### The audit log and the sampling audit

Every decision the `check` command delivers stands in the audit log it was named, one JSON record per line, and the `log` command prints the records back. The `audit` command reads a log whole and prints a sampling report. The report counts the classes of records the log holds and returns the allows that carry a recorded risk score, highest score first, up to the sample size asked for.

The log behind this report holds the five decisions from the runs above, four plain decision records and one model referred allow.

```
ironpost audit --log audit.jsonl --sample 2
```

```
{"counts":{"first_format":4,"lines":5,"ranked":1,"scored_not_allowed":0,"unscored":0},"format":"ironpost-audit/1","requested":2,"returned":1,"sample":[{"line":5,"rank":1,"record":{"at":"2026-11-07T08:12:42.338978+00:00","call_digest":"sha256:50fe5590847f06ce5ed99d39245ad31286f7b4079844dc28441243ae1c1d0249","decision":"allow","format":"ironpost-decision/2","interpreter":false,"model":{"confidence":0.93,"failure":null,"fallback":"none","model":"jev-1.14.0","probabilities":{"allow":0.93,"deny":0.03,"escalate":0.03,"other":0.01},"request_digest":"sha256:0e55013cdfa1ffd92d545af2337fe4c5530ee856e32c4b83140336f06f74bd7b","risk_score":4.2,"verdict":"allow"},"reason":"shell calls whose safety turns on the stated task","rewritten_call":null,"source":{"rule":"judge-shell","type":"model"}},"risk_score":4.2}]}
exit 0
```

A sample of two returns the one ranked record that stands in the log.

### The Python binding

The binding wraps the same library for Python callers. It exposes `check`, `validate_policy`, `explain`, `read_log`, and `audit_log`, and the provider codec functions `detect_provider`, `format_provider_request`, and `normalize_provider_reply`, alongside `DEFAULT_JUDGE_MODEL` and `JUDGE_MODELS` of obligation PC-35. Refusals raise a subclass of `IronpostError` carrying the same message the command line prints. Build locally with `maturin` from a virtual environment or install from PyPI.

```sh
python3 -m venv .venv
.venv/bin/pip install maturin
.venv/bin/maturin develop --manifest-path bindings/Cargo.toml
```

The script below decides the same `rm` call the quickstart denies, through the library rather than the binary, and reads the log back. The count it prints is one, because the log starts empty and the script appends its decision before it reads.

```python
import json
from pathlib import Path

import ironpost

fixtures = Path("tests/fixtures")
policy = json.loads((fixtures / "policy-full.json").read_text())
call = json.loads((fixtures / "call-shell-deny.json").read_text())

decision = ironpost.check(policy, call, "binding-audit.jsonl", "2026-11-07T00:00:00+00:00")
print(decision["decision"], decision["source"])
print(len(ironpost.read_log("binding-audit.jsonl")))
```

```text
deny {'type': 'rule', 'rule': 'deny-rm'}
1
```

### System One providers and destination path matching

Ironpost defaults `judgment.model` to `jev-1.14.0` when omitted and ships pure deterministic provider wire codecs in its `providers` module and the Python binding across five System One decision model families, TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3`, `pplx-decider-latest`, `pplx-decider-flash-v1.3`, `pplx-decider-flash-latest`), and Cloudflare (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash`). The standalone standard-library helper `examples/decision_judge.py` reads the provider API key from the environment (such as `TYPESAFE_API_KEY`, `GEMINI_API_KEY`, or `DECISION_API_KEY`) and connects `--judge` to the HTTPS endpoint matching `judgment.model` while keeping the core library free of network and credential dependencies. File rules also accept an optional `path2` matcher (`exact`, `prefix`, or `glob`) to guard raw and lexically normalized destination paths on `move` calls.

```sh
ironpost check --policy judge-policy.json --log audit.jsonl --judge "python3 examples/decision_judge.py --provider typesafe" call-judge.json
```

### Optional composition

![ironpost safety stack](docs/assets/safety-stack.svg)

Ironpost is completely standalone and depends on zero sibling packages. In hosts that combine multiple tools, a harness can check `arvin` for the current run stage, pass each proposed tool call through `ironpost check`, redeem scoped short-lived credentials through `nightlatch` only after an `allow` decision, and execute approved commands inside a disposable `mayflybox` sandbox. Follow [Four-Tool Suite Composition](https://david-engelmann.github.io/mayflybox/suite-composition.html) and run [`examples/suite-composition/run.py`](https://github.com/david-engelmann/mayflybox/blob/main/examples/suite-composition/run.py) to test the full four-tool loop end to end.

## Guides and examples

Read [docs/GUIDE.md](docs/GUIDE.md) or the [12-chapter Operator Handbook](https://david-engelmann.github.io/ironpost/) for the complete operator and policy authoring reference covering fixed evaluation order, shell and file and network matchers, `move` destination `path2` normalization, `rewrite` staging, System One referrals, `validate` and `explain`, MCP server setup, the WASM playground, and audit log sampling, and see [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) for contributor gates and vulnerability reporting. Browse [examples/README.md](examples/README.md), start from [examples/policies/coding_agent_policy.json](examples/policies/coding_agent_policy.json), run [examples/quickstart.rs](examples/quickstart.rs) and [examples/agent_gate.py](examples/agent_gate.py), inspect standalone hooks under [examples/hooks](examples/hooks), or connect live System One providers through [examples/decision_judge.py](examples/decision_judge.py).

```sh
cargo build --bin ironpost
cargo run --example quickstart
python3 examples/agent_gate.py
```

## Status

The gate, validation, dry-run explanation, MCP server, WebAssembly playground, System One referral, and sampling audit all work today. Ironpost checks shell and file and network calls against a policy, refers the calls its rules leave open when a judge is configured, appends every decision it delivers to an audit log, and samples that log on request. The Python binding carries the matching library operations.

Ironpost executes nothing and wires into no harness. A harness or a person presents each call and acts on each decision, and no model access is bundled, so a referring policy needs a judge program from the operator or a transport handed to the binding.

The contract lives in CONTRACT.md. Obligations S1 to S5 stand as the setup record. Obligations PC-1 to PC-12 state the behaviour of the gate, PC-13 to PC-20 state the behaviour of the referral and the judgment, PC-21 to PC-25 state the behaviour of the sampling audit, and PC-26 states the interior of the referral, and PC-27 to PC-29 state the doctrine the gathered population supports, and PC-30 to PC-32 state the successor doctrine the two gatherings support, and PC-33 states the bar the recorded population supports, and PC-34 states the seam under a failed consultation, and PC-35 states the default model and the provider wire codecs, and PC-36 states destination path matching on move calls and the version flag, and PC-37 states the v0.2.0 release packaging and type stub rules, and PC-38 states the operator guide, the starter policy, the runnable quickstarters, and the verified install commands, PC-39 states the visual SVG assets, the README and guide architecture sections, the contributor documentation, the issue templates, and workspace rustdoc generation, and PC-40 states the v0.3.0 version parity, workspace scanner isolation, shell completions, checksum installer, adaptive SVGs, and mdBook operator handbook, and PC-41 states supply-chain hygiene, Node-24 workflows, Windows and Homebrew installers, and deterministic benchmarks, and PC-42 states policy validation summaries and read-only call explanation, and PC-43 states the MCP stdio server, multi-client AI plugin manifests, agent skill, and standalone hook recipes, and PC-44 states wasm32 library support and the zero-server browser policy playground, and PC-45 states v0.4.0 launch parity, deterministic brand visuals and terminal demo recording, storefront README, and the twelve-chapter handbook.

The continuous integration workflow runs the full suite, the Python binding smoke, `cargo deny`, and the HOL plugin scan (`100/100`) on every push and pull request.

The remote seed was verified on 2026-11-02 against the staged seed, and its commit is 46b1cafe58e78f9b0820b81800b6727cc2ffae60, a parentless commit holding exactly README.md and LICENSE and .gitignore.

## License

MIT. See [LICENSE](LICENSE).
