# Security Model and Verification

## Release archive verification

```sh
curl -fsSLO https://github.com/david-engelmann/ironpost/releases/download/v0.3.0/ironpost-v0.3.0-x86_64-unknown-linux-gnu.tar.gz
curl -fsSLO https://github.com/david-engelmann/ironpost/releases/download/v0.3.0/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

## Operational boundaries

- Always pair prefix-based `allow` or `rewrite` file rules with explicit `deny` rules blocking `..` path traversal segments on both `path` and `path2` (as shown in `examples/policies/coding_agent_policy.json`).
- Note that `--judge CMD` executes `CMD` through the host shell (`sh -c` on Unix, `cmd /C` on Windows) so operator-supplied arguments work cleanly, meaning `--judge` strings must come only from trusted operator configuration and never from untrusted agent input.
- Report suspected vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/ironpost/security/advisories/new).
