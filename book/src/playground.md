# Zero-Server WASM Policy Playground

The [live Policy Playground](https://david-engelmann.github.io/ironpost/playground/) compiles the pure Rust `ironpost` engine (`validate_policy_summary`, `explain`, `canonical`, `call_digest`, and `JudgeTransport`) directly to `wasm32-unknown-unknown` inside a standalone browser UI with zero backend server, zero network requests, and zero credentials.

## Interactive capabilities

- Six curated presets covering `allow`, parent traversal `deny`, path-staging `rewrite`, high-confidence judge `allow`, low-confidence `escalate`, and transport failure injection.
- Side-by-side live editors for `ironpost-policy/1` policies and `ironpost-call/1` calls with immediate evaluation on every keystroke and one-click canonical formatting.
- Interactive System One judge simulator featuring a verdict dropdown, live confidence slider crossing the `0.75` threshold bar, `queue` versus `none` escalation toggle, and failure-class injector (`transport_failure`, `silence`, `malformed_reply`, `disabled`).
- Five-stage visual evaluation waterfall highlighting `malformed`, `policy_error`, `deny_rule`, `rule`, and `model` or `default` alongside normalized path metadata, shadowed rules, policy lint warnings, and canonical SHA-256 digests.

## Building locally

Build the WebAssembly bundle into `playground/target/pkg`, stage the web files under `target/mdbook/playground`, and serve locally for offline verification.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.91.1
wasm-pack build playground --target web --out-dir target/pkg --no-opt
mkdir -p target/mdbook/playground
cp playground/web/index.html target/mdbook/playground/
cp playground/target/pkg/*.js playground/target/pkg/*.wasm target/mdbook/playground/
python3 -m http.server --directory target/mdbook/playground 8080
```
