//! Deterministic microbenchmark harness for ironpost.
//!
//! Measures strict JSON parsing, policy evaluation across allow, rewrite,
//! path2 traversal deny, and shell deny, canonical SHA-256 call digesting,
//! and lexical normpath throughput with zero external dependencies.

use std::path::Path;
use std::time::Instant;

use ironpost::{call_digest, evaluate, load_policy, normpath, strict_parse};

fn run_bench_loop<F: FnMut()>(name: &str, iters: u64, mut f: F) {
    for _ in 0..500 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    let secs = elapsed.as_secs_f64();
    let ns_per_op = (elapsed.as_nanos() as f64) / (iters as f64);
    let ops_per_sec = (iters as f64) / secs;
    println!("{name}: {iters} iters in {secs:.3}s ({ns_per_op:.0} ns/op, {ops_per_sec:.0} ops/s)");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let policy_raw =
        std::fs::read_to_string(repo_root.join("examples/policies/coding_agent_policy.json"))?;
    let policy_doc = strict_parse(&policy_raw)?;
    let policy = load_policy(&policy_doc)?;

    let allow_raw =
        r#"{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/src/lib.rs"}"#;
    let rewrite_raw = r#"{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/report.txt"}"#;
    let path2_raw = r#"{"format":"ironpost-call/1","kind":"file","operation":"move","path":"/work/a","path2":"/var/../etc/hosts"}"#;
    let shell_deny_raw =
        r#"{"format":"ironpost-call/1","kind":"shell","argv":["/bin/rm","-rf","/work"]}"#;

    let allow_call = strict_parse(allow_raw)?;
    let rewrite_call = strict_parse(rewrite_raw)?;
    let path2_call = strict_parse(path2_raw)?;
    let shell_deny_call = strict_parse(shell_deny_raw)?;
    let at = "2031-05-04T12:00:00+00:00";

    run_bench_loop("strict_parse (file call)", 20_000, || {
        let parsed = strict_parse(allow_raw).unwrap();
        std::hint::black_box(parsed);
    });
    run_bench_loop("call_digest (canonical + sha256)", 20_000, || {
        let d = call_digest(&allow_call);
        std::hint::black_box(d);
    });
    run_bench_loop("evaluate (allow-work-read)", 20_000, || {
        let d = evaluate(Some(&policy), None, &allow_call, at);
        std::hint::black_box(d);
    });
    run_bench_loop("evaluate (stage-output-writes rewrite)", 20_000, || {
        let d = evaluate(Some(&policy), None, &rewrite_call, at);
        std::hint::black_box(d);
    });
    run_bench_loop("evaluate (path2 traversal deny)", 20_000, || {
        let d = evaluate(Some(&policy), None, &path2_call, at);
        std::hint::black_box(d);
    });
    run_bench_loop("evaluate (shell deny-rm-path)", 20_000, || {
        let d = evaluate(Some(&policy), None, &shell_deny_call, at);
        std::hint::black_box(d);
    });
    run_bench_loop("normpath (traversal normalization)", 50_000, || {
        let n = normpath("/work/out/../../etc/../var/log/agent.log");
        std::hint::black_box(n);
    });

    Ok(())
}
