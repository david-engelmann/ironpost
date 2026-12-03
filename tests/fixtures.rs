//! Equivalence checks over the frozen fixtures.
//!
//! Every document in tests/fixtures was written by the Python
//! implementation of Round 1, and the manifest beside them
//! records their hashes, their productions, and their truths.
//! This suite checks the hashes, loads each policy and compares
//! the broken one's refusal message with the record, evaluates
//! each recorded case and compares the decision against the
//! expected file field by field, reads the audit log back
//! whole, and appends the network decision to a copy of the
//! log and compares the bytes against the continued log the
//! Python implementation produced.

#[allow(dead_code)]
mod common;

use std::path::{Path, PathBuf};

use ironpost::{append_decision, evaluate, load_policy, read_log, strict_parse, Value};
use sha2::{Digest, Sha256};

const AT: &str = "2026-11-02T10:00:00+00:00";

const INVENTORY: [(&str, &str, usize); 23] = [
    (
        "audit-log-continued.jsonl",
        "392fae42517cc05ac4771f9af1bc00be5b1edccd6f160dc8080622d9d2ff2496",
        1526,
    ),
    (
        "audit-log.jsonl",
        "0662f31b2a194b1a4504f07e984eab7133986e2c245d98157602270da74b8296",
        1225,
    ),
    (
        "call-file-normalized.json",
        "c8c199fa8a39f5e378b91f1abddf5ab1b71906b2b73a8dfd5f523aca29085222",
        104,
    ),
    (
        "call-file-rewrite.json",
        "ca247db04bdc2ab9ed8f243db0a60e6b0f0419ca8c266268e71fab13f78d8de5",
        110,
    ),
    (
        "call-malformed.json",
        "d1d132fcfae945967ee7ec4c6548d5d36333ea6d18c84ae14888720360a3679a",
        53,
    ),
    (
        "call-network-explicit.json",
        "ac29452cb04e60d5e576282fffe88ae978482abfb9a2a9fc35c34ef734a844ee",
        123,
    ),
    (
        "call-network-url.json",
        "b69f678668e44dc2fb3cb4126a374377e517d01bf3e6674589a307a71e02fb41",
        117,
    ),
    (
        "call-shell-allow.json",
        "38753bac3760fdcd8e8946488d1e332b1b828d07bc736bf85b8e57ad2f0d24a8",
        90,
    ),
    (
        "call-shell-deny.json",
        "491b91a9fb05cdd2d4933b20b40137704534c31646600805e46723c7c6859378",
        88,
    ),
    (
        "call-shell-interpreter.json",
        "c9bcdd3f2d85172ab6a97a4a1c57c591097e5012ea46f17d71f081d1eb42f090",
        104,
    ),
    (
        "expected/policy-default-allow--call-file-normalized.json",
        "46410a93c24a50f0d067cb967094ead3c9ae1e4c47c8ea95e780ab9c2c745f51",
        299,
    ),
    (
        "expected/policy-default-allow--call-shell-allow.json",
        "d194085e16e699d30ab55bfadc12f526afb20c409fd9b378041d495bb06b0c7f",
        299,
    ),
    (
        "expected/policy-full--call-file-normalized.json",
        "bbaf5006dc33e98ad1c659ba5670c23bb0f122507e17fe0503393c6a2c85a035",
        349,
    ),
    (
        "expected/policy-full--call-file-rewrite.json",
        "3032188f6e2d5f71a04fab85fab57b43434fd905b54979bf779b56cbeee7e5c2",
        462,
    ),
    (
        "expected/policy-full--call-malformed.json",
        "0e81e8143c1afdfdeaca2da6079cfcca8bee43b63ddf241d1be74dccf5d5cfb2",
        300,
    ),
    (
        "expected/policy-full--call-network-explicit.json",
        "f603adab5780f816686522142c911520048421a736a5a5c677558c7cb8c56835",
        298,
    ),
    (
        "expected/policy-full--call-network-url.json",
        "5c5cfa1d6d7d7a229c1b5f0cc4667fd3856f5b79c0ea9907170a7ad5a10c39e1",
        349,
    ),
    (
        "expected/policy-full--call-shell-allow.json",
        "009b95805edf0732873885f658fb4edd5d0cc4fbc8c864c67f1c171db1af83d3",
        333,
    ),
    (
        "expected/policy-full--call-shell-deny.json",
        "d311cdb70bf8fcc33486ec90faca7fb38704b2975ecb92d52af6cb1497eceefb",
        343,
    ),
    (
        "expected/policy-full--call-shell-interpreter.json",
        "8f775a91ca28283442e8933b8f241dc7bb7893cdf83217dc61737706d50fface",
        297,
    ),
    (
        "policy-broken.json",
        "ec52704d291019c80dc289177dd6d43a57f48bd47815f435bd03a66fd64bb097",
        202,
    ),
    (
        "policy-default-allow.json",
        "8d3ee30575bfe97f392da346b7069e46c1a40b8856d6cb4a76d1ee149bb89ae8",
        292,
    ),
    (
        "policy-full.json",
        "2625bce5b967290a1941dc8bfb582a2f9274c39edaf100f18ffc2229fb2a4ac0",
        1331,
    ),
];

fn fixtures_dir() -> PathBuf {
    common::root().join("tests").join("fixtures")
}

fn read_fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures_dir().join(name)).unwrap()
}

fn parse_fixture(name: &str) -> Value {
    let bytes = read_fixture(name);
    let text = String::from_utf8(bytes).unwrap();
    strict_parse(&text).unwrap()
}

fn temp_dir(tag: &str) -> PathBuf {
    common::temp_dir_with("ironpost-fixtures-test", tag)
}

#[test]
fn fixture_hashes_match_the_manifest() {
    for (name, expected_hash, expected_len) in INVENTORY {
        let bytes = read_fixture(name);
        assert_eq!(bytes.len(), expected_len, "{name}");
        let digest = Sha256::digest(&bytes);
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(hex, expected_hash, "{name}");
    }
}

#[test]
fn fixture_policies_load_and_the_broken_one_refuses_with_the_recorded_message() {
    load_policy(&parse_fixture("policy-full.json")).unwrap();
    load_policy(&parse_fixture("policy-default-allow.json")).unwrap();
    let error = load_policy(&parse_fixture("policy-broken.json")).unwrap_err();
    assert_eq!(error.0, "the match of rule empty holds no condition");
}

const CASES: [(&str, &str); 10] = [
    ("policy-full", "call-shell-allow"),
    ("policy-full", "call-shell-deny"),
    ("policy-full", "call-shell-interpreter"),
    ("policy-full", "call-file-rewrite"),
    ("policy-full", "call-file-normalized"),
    ("policy-full", "call-network-url"),
    ("policy-full", "call-network-explicit"),
    ("policy-full", "call-malformed"),
    ("policy-default-allow", "call-shell-allow"),
    ("policy-default-allow", "call-file-normalized"),
];

#[test]
fn fixture_cases_decide_as_the_python_implementation_decided() {
    for (policy_name, call_name) in CASES {
        let policy = load_policy(&parse_fixture(&format!("{policy_name}.json"))).unwrap();
        let call = parse_fixture(&format!("{call_name}.json"));
        let expected = parse_fixture(&format!("expected/{policy_name}--{call_name}.json"));
        let decision = evaluate(Some(&policy), None, &call, AT);
        assert_eq!(
            ironpost::canonical(&decision),
            ironpost::canonical(&expected),
            "{policy_name} with {call_name}"
        );
    }
}

#[test]
fn fixture_audit_log_reads_back_whole() {
    let dir = temp_dir("read-log");
    let log_path = dir.join("audit.jsonl");
    std::fs::write(&log_path, read_fixture("audit-log.jsonl")).unwrap();
    let records = read_log(&log_path).unwrap();
    assert_eq!(records.len(), 4);
    let outcomes: Vec<&str> = records
        .iter()
        .map(|record| record.get("decision").unwrap().as_str().unwrap())
        .collect();
    assert_eq!(outcomes, ["allow", "deny", "rewrite", "deny"]);
}

#[test]
fn a_rust_append_continues_the_python_log_byte_for_byte() {
    let dir = temp_dir("append-log");
    let log_path = dir.join("audit.jsonl");
    std::fs::write(&log_path, read_fixture("audit-log.jsonl")).unwrap();
    let policy = load_policy(&parse_fixture("policy-full.json")).unwrap();
    let call = parse_fixture("call-network-url.json");
    let decision = evaluate(Some(&policy), None, &call, AT);
    append_decision(&log_path, &decision).unwrap();
    let continued = std::fs::read(&log_path).unwrap();
    assert_eq!(continued, read_fixture("audit-log-continued.jsonl"));
    let records = read_log(&log_path).unwrap();
    assert_eq!(records.len(), 5);
}

#[test]
fn the_fixture_paths_are_relative_in_the_manifest() {
    let manifest = std::fs::read_to_string(fixtures_dir().join("MANIFEST.md")).unwrap();
    assert!(!manifest.contains("/home/"));
    for (name, _, _) in manifest_inventory(&manifest) {
        assert!(!Path::new(name).is_absolute(), "{name}");
    }
}

/// The inventory lines of the fixtures MANIFEST, parsed as
/// (name, sha256, length) triples in the order they stand.
fn manifest_inventory(manifest: &str) -> Vec<(&str, &str, usize)> {
    let mut named = Vec::new();
    for line in manifest.lines() {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let mut parts = rest.split(", ");
        let name = parts.next().unwrap();
        let hash = parts.next().unwrap().strip_prefix("sha256 ").unwrap();
        let length: usize = parts
            .next()
            .unwrap()
            .strip_suffix(" bytes")
            .unwrap()
            .parse()
            .unwrap();
        named.push((name, hash, length));
    }
    named
}

#[test]
fn the_manifest_inventory_agrees_with_the_checked_inventory() {
    let manifest = std::fs::read_to_string(fixtures_dir().join("MANIFEST.md")).unwrap();
    let named = manifest_inventory(&manifest);
    assert_eq!(named.len(), INVENTORY.len());
    for (recorded, checked) in named.iter().zip(INVENTORY.iter()) {
        assert_eq!(recorded, checked);
    }
}
