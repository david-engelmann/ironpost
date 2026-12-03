# Design write-up

This page explains what ironpost does, why a gate like it matters now, how the gate decides, and which numbers were measured by running commands. The crate, the binary, the Python package, and the record formats are named portcullis on this base, so every command below says portcullis.

## What it is

Ironpost is a local tool-call firewall. A harness hands it one policy document and one structured call record that describes a shell, file, or network call an agent wants to make. It returns one decision record that says allow, deny, rewrite, or escalate, and it appends that record to an audit log before the decision counts as delivered. It executes nothing itself. The harness acts on the decision.

## Why it matters now

Coding agents run commands, edit files, and reach the network on a person's machine, and the person usually cannot read each call before it runs. A prompt that says "do not delete files" is a request. A rule that denies `rm` before the call runs is a control. Ironpost is the small piece that turns the second kind of sentence into a decision with a reason and a log line that someone can read afterwards.

## How it works

### One fixed order

Every call runs through the same sequence, so a permissive rule can never shadow a safety block.

| Step | What it checks | Outcome |
| --- | --- | --- |
| Strict parse | Malformed JSON or duplicate keys at any depth | Caller error, exit 2, nothing appended |
| Call schema | The call matches the exact fields of its kind | Deny with source malformed |
| Policy check | The policy file reads, parses, and validates | Deny with source policy error |
| Deny rules | Every matching deny rule, in policy order | Deny on the first match |
| Allow, rewrite, judge rules | The first matching rule in policy order | Allow, rewrite, or a model referral |
| Policy default | Anything no rule matched | The default, allow or deny |

The fail closed behaviour is visible from the command line. Run these from a clone, after `cargo build --release --bin portcullis`, with `PORTCULLIS=target/release/portcullis`.

```
$PORTCULLIS check --policy tests/fixtures/policy-full.json --log audit.jsonl tests/fixtures/call-malformed.json
$PORTCULLIS check --policy tests/fixtures/policy-broken.json --log audit.jsonl tests/fixtures/call-shell-allow.json
```

The first call has no argv, so it is denied with source type malformed. The second call is valid, but the policy is broken, so the call is denied with source type policy error and the detail names the rule that holds no condition. Both exit 1.

### Rewrite instead of refuse

A rewrite rule answers with a substitute call. The sample policy stages file writes, so a write under `/work/out` comes back as a write to `/work/staging/out.txt`, and the decision record carries the rewritten call. The agent keeps working and the real path is never touched.

### Referral for the calls rules leave open

A judge rule refers the calls it matches to a decision model through a program or transport the operator supplies. Confidence below the policy threshold, or any failure to consult, never allows the call. It resolves to escalate or deny, as the policy says. No model access is bundled, and the quickstart answers from a recorded reply so it runs offline.

### The audit log

Every delivered decision is one JSON line. The `audit` command reads a log whole and returns the allows that carry a recorded risk score, highest first, so a reviewer reads the riskiest approvals before the rest.

## Measured results

These numbers come from one run on one machine, an Apple M3 Max on macOS, Rust 1.100.0 stable. They show the size of the tool, and they are not a benchmark. The project's CI pins a different toolchain, so test counts on CI can differ in detail.

| What was measured | Command | Result |
| --- | --- | --- |
| Time for 200 sequential `check` runs of an allowed call, process start and log append included | `time (for i in $(seq 1 200); do $PORTCULLIS check --policy tests/fixtures/policy-full.json --log /tmp/audit.jsonl tests/fixtures/call-shell-allow.json > /dev/null; done)` | 1.498 s total, about 7.5 ms per call |
| Lines in the log after those runs | `wc -l /tmp/audit.jsonl` | 200, one per call |
| Tests passing across the workspace | `cargo test --workspace` | 347 passed, 0 failed |
| Fixture files in `tests/fixtures` | `ls tests/fixtures \| wc -l` | 16 |

Delete `/tmp/audit.jsonl` before the timing loop, or the line count will include earlier runs.

## What it does not do

Ironpost does not run the call, wire itself into a harness, bundle model access, or sandbox the process that runs an allowed call. See the scope table in the [README](../README.md#scope-and-boundaries) for the full list, and [GUIDE.md](GUIDE.md) for policy authoring.
