# Shell Completions and Defense-in-Depth Integration

## Installing shell completions

```sh
ironpost completions bash > ~/.local/share/bash-completion/completions/ironpost
ironpost completions zsh > ~/.zfunc/_ironpost
ironpost completions fish > ~/.config/fish/completions/ironpost.fish
ironpost completions powershell > ironpost.ps1
```

## Wiring `ironpost` into an agent harness

```python
import ironpost

decision = ironpost.check(
    policy_doc,
    proposed_call,
    "audit.jsonl",
    "2031-05-04T12:00:00+00:00",
)
if decision["decision"] == "allow":
    effective_call = proposed_call
elif decision["decision"] == "rewrite":
    effective_call = decision["rewritten_call"]
else:
    raise PermissionError(f"blocked by ironpost ({decision['decision']})")
```

When composed with `arvin`, `nightlatch`, and `mayflybox`, check `arvin` for the run stage first, gate each call with `ironpost`, redeem scoped secrets via `nightlatch` only after `allow` or `rewrite`, and execute inside `mayflybox`.
