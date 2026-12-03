# Examples

Run each command from the repository root. The crate and binary are named portcullis on this base.

| File | What it shows | Run it |
| --- | --- | --- |
| [quickstart.rs](quickstart.rs) | Four calls against the starter policy, then a log read and a risk sample | `cargo run -q --example quickstart` |
| [agent_gate.py](agent_gate.py) | The same four decisions through the command line from standard library Python | `cargo build --bin portcullis && python3 examples/agent_gate.py` |
| [decision_judge.py](decision_judge.py) | A judge helper that posts a referral to a live model provider | Needs a provider key, so it has no captured output here |
| [policies/coding_agent_policy.json](policies/coding_agent_policy.json) | The starter policy both runs above load | Read it, then copy and tailor it |

## Captured output

The Rust quickstart prints these lines.

```
1. workspace read -> allow
2. output write -> rewrite (/work/staging/out.txt)
3. move into /etc -> deny (deny-move-into-etc)
4. shell cargo test -> model allow (jev-1.14.0)
5. audit log verified (4 entries, 1 risk-ranked sample)
```

The Python gate prints these lines.

```
1. read /work/README.md -> allow
2. write /work/out/patch.diff -> rewrite /work/staging/out.txt
3. move -> /etc/hosts -> deny deny-move-into-etc
4. shell git status -> allow (jev-1.14.0)
5. audit sample returned 1 scored allow
```

Both runs use a temporary audit log they remove on exit, and both answer the referral from a recorded reply, so neither needs model access or a network.
