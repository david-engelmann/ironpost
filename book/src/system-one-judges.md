# System One Decision Judges

When static matchers cannot resolve whether an open-ended shell or network call aligns with the stated task, set rule `action` to `judge` and configure a policy `judgment` object.

## Policy configuration and default model

- `threshold` sits strictly above `0.0` up to `1.0` inclusive (`0.75` in the starter policy).
- `escalation` selects `queue` (emitting `escalate`) or `none` (failing closed to `deny`) whenever confidence falls below `threshold`, when the model returns `other`, or when a transport failure occurs.
- `model` defaults to `jev-1.14.0` when omitted.

## Supported provider dialects

Ironpost includes pure, zero-network request and reply wire codecs across five System One decision model families in the `providers` module and Python binding.

| Provider | Model identifiers | Codec helper focus |
| --- | --- | --- |
| TypeSafe | `jev-1.14.0`, `jev-1.13.0` | Native probabilities and 1-to-10 risk score |
| Google | `gemini-decision-1` | Structured verdict and probability normalization |
| OpenAI | `gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b` | Canonical JSON wrapper translation |
| Perplexity | `pplx-decider-v1.3`, `pplx-decider-latest`, `pplx-decider-flash-v1.3`, `pplx-decider-flash-latest` | Choice and calibration mapping |
| Cloudflare | `@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash` | Edge worker dialect normalization |

## Offline testing and HTTPS bridge

Use `FixtureTransport` in Rust or a Python callback function for zero-network tests. When deploying with live endpoints, pass `examples/decision_judge.py` via `--judge` so credentials remain outside the `ironpost` binary.
