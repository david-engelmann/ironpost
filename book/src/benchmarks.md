# Benchmarks and Performance

Ironpost keeps the deterministic core allocation-lean with zero external runtime dependencies beyond `sha2` (and `fs2` for exclusive audit log locking on non-WASM targets).

## Running the benchmark harness

Run `examples/bench.rs` in release mode to measure strict JSON parsing, canonical SHA-256 digests, full rule evaluation, and `normpath` traversal collapsing on your hardware.

```sh
cargo run --release --example bench
```

## Reference measurements at v0.4.0

Measured locally on Apple Silicon (`rustc 1.91.1`, `--release`).

| Operation | Latency per op | Throughput |
| --- | --- | --- |
| `normpath` traversal normalization | `169 ns/op` | `5,919,232 ops/s` |
| `strict_parse` duplicate-key JSON parse | `732 ns/op` | `1,365,755 ops/s` |
| `call_digest` canonical JSON + SHA-256 | `2,293 ns/op` | `436,168 ops/s` |
| `evaluate` shell deny rule (`deny-rm-path`) | `2,849 ns/op` | `351,012 ops/s` |
| `evaluate` file allow rule (`allow-work-read`) | `7,132 ns/op` | `140,215 ops/s` |
| `evaluate` move `path2` traversal deny | `7,624 ns/op` | `131,158 ops/s` |
| `evaluate` staged file write rewrite | `8,370 ns/op` | `119,476 ops/s` |
