# Fixture manifest

The documents in this folder were written by the Python implementation of ironpost on main and frozen here as equivalence ground truth for the Rust port that opens Round 2. A producer script drove the public library surface of that implementation, loading policies, evaluating calls at the fixed instant 2026-11-02T10:00:00+00:00, and appending decisions to an audit log, and the files below are its output, copied without editing. Every document is synthetic and written for this repo. The Rust fixture suite checks the hashes recorded here, loads each policy, evaluates each recorded case and compares the decision field by field against the expected file, reads the audit log back whole, and appends the network decision to its own copy of the log and compares the bytes against the continued log the Python implementation produced.

## Inventory

- audit-log-continued.jsonl, sha256 392fae42517cc05ac4771f9af1bc00be5b1edccd6f160dc8080622d9d2ff2496, 1526 bytes
- audit-log.jsonl, sha256 0662f31b2a194b1a4504f07e984eab7133986e2c245d98157602270da74b8296, 1225 bytes
- call-file-normalized.json, sha256 c8c199fa8a39f5e378b91f1abddf5ab1b71906b2b73a8dfd5f523aca29085222, 104 bytes
- call-file-rewrite.json, sha256 ca247db04bdc2ab9ed8f243db0a60e6b0f0419ca8c266268e71fab13f78d8de5, 110 bytes
- call-malformed.json, sha256 d1d132fcfae945967ee7ec4c6548d5d36333ea6d18c84ae14888720360a3679a, 53 bytes
- call-network-explicit.json, sha256 ac29452cb04e60d5e576282fffe88ae978482abfb9a2a9fc35c34ef734a844ee, 123 bytes
- call-network-url.json, sha256 b69f678668e44dc2fb3cb4126a374377e517d01bf3e6674589a307a71e02fb41, 117 bytes
- call-shell-allow.json, sha256 38753bac3760fdcd8e8946488d1e332b1b828d07bc736bf85b8e57ad2f0d24a8, 90 bytes
- call-shell-deny.json, sha256 491b91a9fb05cdd2d4933b20b40137704534c31646600805e46723c7c6859378, 88 bytes
- call-shell-interpreter.json, sha256 c9bcdd3f2d85172ab6a97a4a1c57c591097e5012ea46f17d71f081d1eb42f090, 104 bytes
- expected/policy-default-allow--call-file-normalized.json, sha256 46410a93c24a50f0d067cb967094ead3c9ae1e4c47c8ea95e780ab9c2c745f51, 299 bytes
- expected/policy-default-allow--call-shell-allow.json, sha256 d194085e16e699d30ab55bfadc12f526afb20c409fd9b378041d495bb06b0c7f, 299 bytes
- expected/policy-full--call-file-normalized.json, sha256 bbaf5006dc33e98ad1c659ba5670c23bb0f122507e17fe0503393c6a2c85a035, 349 bytes
- expected/policy-full--call-file-rewrite.json, sha256 3032188f6e2d5f71a04fab85fab57b43434fd905b54979bf779b56cbeee7e5c2, 462 bytes
- expected/policy-full--call-malformed.json, sha256 0e81e8143c1afdfdeaca2da6079cfcca8bee43b63ddf241d1be74dccf5d5cfb2, 300 bytes
- expected/policy-full--call-network-explicit.json, sha256 f603adab5780f816686522142c911520048421a736a5a5c677558c7cb8c56835, 298 bytes
- expected/policy-full--call-network-url.json, sha256 5c5cfa1d6d7d7a229c1b5f0cc4667fd3856f5b79c0ea9907170a7ad5a10c39e1, 349 bytes
- expected/policy-full--call-shell-allow.json, sha256 009b95805edf0732873885f658fb4edd5d0cc4fbc8c864c67f1c171db1af83d3, 333 bytes
- expected/policy-full--call-shell-deny.json, sha256 d311cdb70bf8fcc33486ec90faca7fb38704b2975ecb92d52af6cb1497eceefb, 343 bytes
- expected/policy-full--call-shell-interpreter.json, sha256 8f775a91ca28283442e8933b8f241dc7bb7893cdf83217dc61737706d50fface, 297 bytes
- policy-broken.json, sha256 ec52704d291019c80dc289177dd6d43a57f48bd47815f435bd03a66fd64bb097, 202 bytes
- policy-default-allow.json, sha256 8d3ee30575bfe97f392da346b7069e46c1a40b8856d6cb4a76d1ee149bb89ae8, 292 bytes
- policy-full.json, sha256 2625bce5b967290a1941dc8bfb582a2f9274c39edaf100f18ffc2229fb2a4ac0, 1331 bytes

## Productions and truths

The full policy declares a deny default and five rules covering a shell deny, a shell allow, a file deny on an exact path, a file rewrite into a staging path, and a network allow on one host at port 443. The default allow policy declares an allow default and one file deny on the delete operation. The broken policy carries one rule whose match holds no condition, and loading it under the Python implementation refuses with the message that the match of rule empty holds no condition.

The recorded cases decide as follows at the fixed instant. The full policy allows the listing call from its allow rule, denies the removal call from its deny rule, denies the interpreter call from the default with the interpreter flag set, rewrites the staging write from its rewrite rule, denies the normalized secret read from its file deny rule, allows the url call from its network allow rule, denies the explicit network call from the default, and denies the malformed call as malformed. The default allow policy allows the listing call from the default and allows the normalized secret read from the default, because its only rule speaks to the delete operation.

The audit log holds the first four decisions of the full policy in case order, one canonical line each, appended by the Python implementation under its lock. The continued log is a copy of that log with the network decision appended by the same implementation, and it is the byte target for a Rust append over a copy of the first log.

## Rename

On 2026-12-03 the project was renamed to ironpost. The format tags in these documents were renamed with it, and every call digest and the inventory above were recomputed from the renamed bytes with the Rust implementation, so the documents no longer match the Python output byte for byte. No decision, reason, or field other than the name and the digests changed.
