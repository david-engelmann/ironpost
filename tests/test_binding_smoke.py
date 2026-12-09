"""Consumer proof for the ironpost Python binding.

The Rust suite is the gate. This suite proves the binding
carries the library's behaviour to a Python caller unchanged,
decisions, digests, log records, and refusal texts alike, and
that a log written on one surface reads back whole on the
other. It runs against the binding built by maturin, and it
drives the command line binary for the cross surface checks.
"""

import json
import os
import subprocess
import time
from pathlib import Path

import pytest

import ironpost

REPO_ROOT = Path(__file__).resolve().parents[1]
FIXTURES = REPO_ROOT / "tests" / "fixtures"
AT = "2026-11-02T10:00:00+00:00"


def fixture(name):
    return json.loads((FIXTURES / name).read_text(encoding="utf-8"))


def cli_binary():
    named = os.environ.get("IRONPOST_BIN")
    if named:
        return Path(named)
    subprocess.run(
        ["cargo", "build", "--bin", "ironpost"],
        cwd=REPO_ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    target = os.environ.get("CARGO_TARGET_DIR")
    # Mechanical consequence of Windows portability where Cargo builds
    # the binary with the .exe suffix.
    exe = "ironpost.exe" if os.name == "nt" else "ironpost"
    candidates = []
    if target:
        candidates.append(Path(target) / "debug" / exe)
    candidates.append(REPO_ROOT / "target" / "debug" / exe)
    for candidate in candidates:
        if candidate.exists():
            return candidate
    raise AssertionError("the ironpost binary did not build")


def run_cli(*args, stdin_text=None):
    return subprocess.run(
        [str(cli_binary()), *args],
        input=stdin_text,
        capture_output=True,
        text=True,
    )


class IndexOnly:
    """An object that offers an index and no integer value."""

    def __index__(self):
        return 443


class ForgedBytesInt(int):
    """An int whose to_bytes claims the value is one byte."""

    def to_bytes(self, length, byteorder, *, signed=False):
        return b"\x01"


class EmptyBytesInt(int):
    """An int whose to_bytes hands back no bytes at all."""

    def to_bytes(self, length, byteorder, *, signed=False):
        return b""


class ForgedBitLengthInt(int):
    """An int whose bit_length claims the value is tiny."""

    def bit_length(self):
        return 8


class LyingDict(dict):
    """A dict whose items method invents pairs it does not hold."""

    def items(self):
        return [("format", "ironpost-call/1"), ("kind", "file")]


def network_call(port):
    return {
        "format": "ironpost-call/1",
        "kind": "network",
        "method": "POST",
        "host": "hooks.example.test",
        "port": port,
    }


def test_the_fixture_outcomes_come_back_unchanged(tmp_path):
    policy = fixture("policy-full.json")
    log = tmp_path / "audit.jsonl"
    pairs = [
        ("call-shell-deny.json", "policy-full--call-shell-deny.json"),
        ("call-shell-allow.json", "policy-full--call-shell-allow.json"),
        ("call-file-rewrite.json", "policy-full--call-file-rewrite.json"),
        ("call-malformed.json", "policy-full--call-malformed.json"),
        ("call-network-url.json", "policy-full--call-network-url.json"),
    ]
    for call_name, expected_name in pairs:
        decision = ironpost.check(policy, fixture(call_name), log, AT)
        assert decision == fixture(f"expected/{expected_name}")
    records = ironpost.read_log(log)
    assert [record["decision"] for record in records] == [
        "deny",
        "allow",
        "rewrite",
        "deny",
        "allow",
    ]


def test_deny_beats_allow_on_a_call_matching_both(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "allow-rm",
                "kind": "shell",
                "action": "allow",
                "reason": "removal is allowed by this rule",
                "match": {"argv0": {"exact": "rm"}},
            },
            {
                "id": "deny-rm",
                "kind": "shell",
                "action": "deny",
                "reason": "removal is not run directly",
                "match": {"argv0": {"exact": "rm"}},
            },
        ],
    }
    call = {"format": "ironpost-call/1", "kind": "shell", "argv": ["rm", "x"]}
    decision = ironpost.check(policy, call, tmp_path / "audit.jsonl", AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {"rule": "deny-rm", "type": "rule"}
    assert decision["reason"] == "removal is not run directly"


def test_a_rewrite_is_delivered_without_reevaluation(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "deny-staging",
                "kind": "file",
                "action": "deny",
                "reason": "the staging path is never written directly",
                "match": {"path": {"exact": "/work/staging/out.txt"}},
            },
            {
                "id": "stage-writes",
                "kind": "file",
                "action": "rewrite",
                "reason": "writes land in staging",
                "match": {
                    "operation": {"exact": "write"},
                    "path": {"prefix": "/work/out/"},
                },
                "substitute": {"path": "/work/staging/out.txt"},
            },
        ],
    }
    call = {
        "format": "ironpost-call/1",
        "kind": "file",
        "operation": "write",
        "path": "/work/out/report.txt",
    }
    log = tmp_path / "audit.jsonl"
    decision = ironpost.check(policy, call, log, AT)
    assert decision["decision"] == "rewrite"
    assert decision["source"] == {"rule": "stage-writes", "type": "rule"}
    assert decision["rewritten_call"]["path"] == "/work/staging/out.txt"
    direct = ironpost.check(
        policy,
        {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "write",
            "path": "/work/staging/out.txt",
        },
        log,
        AT,
    )
    assert direct["decision"] == "deny"
    assert direct["source"] == {"rule": "deny-staging", "type": "rule"}


def test_a_broken_policy_denies_everything_as_a_policy_error(tmp_path):
    log = tmp_path / "audit.jsonl"
    decision = ironpost.check(
        fixture("policy-broken.json"), fixture("call-shell-allow.json"), log, AT
    )
    assert decision["decision"] == "deny"
    assert decision["source"] == {
        "detail": "the match of rule empty holds no condition",
        "type": "policy error",
    }
    assert decision["reason"] is None
    assert decision["rewritten_call"] is None
    assert ironpost.read_log(log) == [decision]


def test_a_scalar_policy_denies_as_a_policy_error(tmp_path):
    decision = ironpost.check(
        42, fixture("call-shell-allow.json"), tmp_path / "audit.jsonl", AT
    )
    assert decision["decision"] == "deny"
    assert decision["source"] == {
        "detail": "the policy is not a JSON object",
        "type": "policy error",
    }


def test_a_scalar_call_is_a_malformed_deny(tmp_path):
    decision = ironpost.check(
        fixture("policy-full.json"), ["rm", "x"], tmp_path / "audit.jsonl", AT
    )
    assert decision["decision"] == "deny"
    assert decision["source"] == {"type": "malformed"}
    assert decision["reason"] is None


def test_a_wide_integer_in_the_policy_denies_as_a_policy_error(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "wide-port",
                "kind": "network",
                "action": "allow",
                "reason": "a wide port",
                "match": {
                    "host": {"exact": "hooks.example.test"},
                    "port": {"exact": 10**5000},
                },
            }
        ],
    }
    log = tmp_path / "audit.jsonl"
    decision = ironpost.check(policy, network_call(8443), log, AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {
        "detail": "the document carries an integer too wide to parse",
        "type": "policy error",
    }
    assert ironpost.read_log(log) == [decision]


def test_the_instant_is_recorded_verbatim(tmp_path):
    log = tmp_path / "audit.jsonl"
    policy = fixture("policy-full.json")
    call = fixture("call-shell-allow.json")
    first = ironpost.check(policy, call, log, "2031-03-04T05:06:07+00:00")
    second = ironpost.check(policy, call, log, "1999-12-31T23:59:59+00:00")
    assert first["at"] == "2031-03-04T05:06:07+00:00"
    assert second["at"] == "1999-12-31T23:59:59+00:00"
    assert [record["at"] for record in ironpost.read_log(log)] == [
        "2031-03-04T05:06:07+00:00",
        "1999-12-31T23:59:59+00:00",
    ]


def test_the_log_agrees_between_the_binding_and_the_cli(tmp_path):
    policy = fixture("policy-full.json")
    log = tmp_path / "audit.jsonl"
    decisions = [
        ironpost.check(policy, fixture("call-shell-allow.json"), log, AT),
        ironpost.check(policy, fixture("call-shell-deny.json"), log, AT),
        ironpost.check(policy, fixture("call-file-rewrite.json"), log, AT),
    ]
    assert ironpost.read_log(log) == decisions
    shown = run_cli("log", "--log", str(log))
    assert shown.returncode == 0, shown.stderr
    assert [json.loads(line) for line in shown.stdout.splitlines()] == decisions

    cli_log = tmp_path / "cli-audit.jsonl"
    policy_path = tmp_path / "policy.json"
    call_path = tmp_path / "call.json"
    policy_path.write_text(json.dumps(policy), encoding="utf-8")
    call_path.write_text(
        json.dumps(fixture("call-shell-deny.json")), encoding="utf-8"
    )
    judged = run_cli(
        "check", "--policy", str(policy_path), "--log", str(cli_log), str(call_path)
    )
    assert judged.returncode == 1, judged.stderr
    printed = json.loads(judged.stdout)
    records = ironpost.read_log(cli_log)
    assert len(records) == 1
    assert records[0] == printed
    via_binding = ironpost.check(
        policy, fixture("call-shell-deny.json"), tmp_path / "other.jsonl", AT
    )
    shared = {
        key: value for key, value in via_binding.items() if key != "at"
    }
    assert {key: value for key, value in records[0].items() if key != "at"} == shared

    follow_up = ironpost.check(
        policy, fixture("call-shell-allow.json"), cli_log, AT
    )
    shown = run_cli("log", "--log", str(cli_log))
    assert shown.returncode == 0, shown.stderr
    lines = [json.loads(line) for line in shown.stdout.splitlines()]
    assert lines == [records[0], follow_up]


def test_a_missing_log_and_a_corrupt_log_refuse_with_the_cli_words(tmp_path):
    missing = tmp_path / "no-log.jsonl"
    with pytest.raises(ironpost.CallerError) as caught:
        ironpost.read_log(missing)
    assert str(caught.value) == f"the audit log at {missing} does not stand"
    assert isinstance(caught.value, ironpost.IronpostError)

    log = tmp_path / "audit.jsonl"
    ironpost.check(
        fixture("policy-full.json"), fixture("call-shell-allow.json"), log, AT
    )
    with log.open("a", encoding="utf-8") as handle:
        handle.write("not a record\n")
    with pytest.raises(ironpost.LogCorruptionError) as caught:
        ironpost.read_log(log)
    expected = (
        "the audit log is corrupt at line 2, "
        "the record at line 2 does not parse"
    )
    assert str(caught.value) == expected
    assert isinstance(caught.value, ironpost.IronpostError)
    shown = run_cli("log", "--log", str(log))
    assert shown.returncode == 1
    assert shown.stdout == ""
    assert shown.stderr == f"error: {expected}\n"


def test_an_append_failure_raises_and_delivers_nothing(tmp_path):
    log = tmp_path / "missing-dir" / "audit.jsonl"
    with pytest.raises(ironpost.LogAppendError) as caught:
        ironpost.check(
            fixture("policy-full.json"), fixture("call-shell-allow.json"), log, AT
        )
    assert str(caught.value).startswith(
        f"the decision could not be appended to the audit log at {log}, "
    )
    assert isinstance(caught.value, ironpost.IronpostError)
    with pytest.raises(ironpost.CallerError):
        ironpost.read_log(log)


def test_a_boolean_port_is_judged_malformed_and_never_matched_as_one(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "allow-port-one",
                "kind": "network",
                "action": "allow",
                "reason": "port one on this host is fine",
                "match": {
                    "host": {"exact": "hooks.example.test"},
                    "port": {"exact": 1},
                },
            }
        ],
    }
    log = tmp_path / "audit.jsonl"
    judged = ironpost.check(policy, network_call(True), log, AT)
    assert judged["decision"] == "deny"
    assert judged["source"] == {"type": "malformed"}
    control = ironpost.check(policy, network_call(1), log, AT)
    assert control["decision"] == "allow"
    assert control["source"] == {"rule": "allow-port-one", "type": "rule"}
    other = ironpost.check(policy, network_call(2), log, AT)
    assert other["decision"] == "deny"
    assert other["source"] == {"type": "default"}


def test_a_boolean_argument_index_is_no_index_at_all(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "indexed",
                "kind": "shell",
                "action": "allow",
                "reason": "an indexed argument",
                "match": {"args": [{"index": True, "match": {"exact": "x"}}]},
            }
        ],
    }
    decision = ironpost.check(
        policy, fixture("call-shell-deny.json"), tmp_path / "audit.jsonl", AT
    )
    assert decision["decision"] == "deny"
    assert decision["source"] == {
        "detail": "the match of rule indexed carries an argument condition whose index is not an integer",
        "type": "policy error",
    }


def test_integer_discipline_at_the_document_edge(tmp_path):
    policy = fixture("policy-full.json")
    log = tmp_path / "audit.jsonl"
    wide_values = [
        10**5000,
        -(10**5000),
        ForgedBytesInt(10**5000),
        EmptyBytesInt(10**5000),
        ForgedBitLengthInt(10**5000),
    ]
    for wide in wide_values:
        with pytest.raises(ironpost.CallerError) as caught:
            ironpost.check(policy, network_call(wide), log, AT)
        assert str(caught.value) == (
            "the document carries an integer too wide to parse"
        )
    assert not log.exists()

    judged = ironpost.check(policy, network_call(10**100), log, AT)
    assert judged["decision"] == "deny"
    assert judged["source"] == {"type": "malformed"}
    assert ironpost.read_log(log) == [judged]

    with pytest.raises(TypeError):
        ironpost.check(policy, network_call(IndexOnly()), log, AT)
    assert ironpost.read_log(log) == [judged]


def test_hostile_shapes_refuse_cleanly(tmp_path):
    policy = fixture("policy-full.json")
    call = fixture("call-shell-deny.json")
    log = tmp_path / "audit.jsonl"

    with pytest.raises(TypeError):
        ironpost.check(policy, {1: "x"}, log, AT)
    with pytest.raises(TypeError):
        ironpost.check(
            policy,
            {"format": "ironpost-call/1", "kind": "shell", "argv": {"rm"}},
            log,
            AT,
        )
    with pytest.raises(TypeError):
        ironpost.check({"policy"}, call, log, AT)
    with pytest.raises(ironpost.CallerError) as caught:
        ironpost.check(
            policy,
            {"format": "ironpost-call/1", "kind": "shell", "argv": ["rm\ud800"]},
            log,
            AT,
        )
    assert str(caught.value) == (
        "the document carries a string that is not encodable text"
    )
    assert not log.exists()

    lying = LyingDict(call)
    decision = ironpost.check(policy, lying, log, AT)
    assert decision == fixture("expected/policy-full--call-shell-deny.json")


def test_the_many_starred_glob_answers_inside_its_bound(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "starred",
                "kind": "shell",
                "action": "allow",
                "reason": "the starred name is fine",
                "match": {"argv0": {"glob": "*a*a*a*a*a*a*a*a*a*a*x"}},
            }
        ],
    }
    log = tmp_path / "audit.jsonl"
    long_name = "a" * 5000
    started = time.monotonic()
    missed = ironpost.check(
        policy,
        {"format": "ironpost-call/1", "kind": "shell", "argv": [long_name]},
        log,
        AT,
    )
    missed_elapsed = time.monotonic() - started
    assert missed["decision"] == "deny"
    assert missed["source"] == {"type": "default"}
    assert missed_elapsed < 10.0

    started = time.monotonic()
    hit = ironpost.check(
        policy,
        {"format": "ironpost-call/1", "kind": "shell", "argv": [long_name + "x"]},
        log,
        AT,
    )
    hit_elapsed = time.monotonic() - started
    assert hit["decision"] == "allow"
    assert hit["source"] == {"rule": "starred", "type": "rule"}
    assert hit_elapsed < 10.0


def test_not_a_number_refuses_as_the_reader_refuses_it(tmp_path):
    policy = fixture("policy-full.json")
    log = tmp_path / "audit.jsonl"
    with pytest.raises(ironpost.CallerError) as caught:
        ironpost.check(policy, network_call(float("nan")), log, AT)
    assert str(caught.value) == "the document does not parse"
    assert not log.exists()

    nan_policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "rules": [
            {
                "id": "nan-port",
                "kind": "network",
                "action": "allow",
                "reason": "a port that is not a number",
                "match": {"port": {"exact": float("nan")}},
            }
        ],
    }
    decision = ironpost.check(nan_policy, network_call(8443), log, AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {
        "detail": "the document does not parse",
        "type": "policy error",
    }

    overflowed = ironpost.check(policy, network_call(float("inf")), log, AT)
    assert overflowed["decision"] == "deny"
    assert overflowed["source"] == {"type": "malformed"}

    call_path = tmp_path / "nan-call.json"
    call_path.write_text(
        '{"format": "ironpost-call/1", "kind": "network", "method": "POST",'
        ' "host": "hooks.example.test", "port": NaN}',
        encoding="utf-8",
    )
    policy_path = tmp_path / "policy.json"
    policy_path.write_text(json.dumps(policy), encoding="utf-8")
    judged = run_cli(
        "check",
        "--policy",
        str(policy_path),
        "--log",
        str(tmp_path / "cli.jsonl"),
        str(call_path),
    )
    assert judged.returncode == 2
    assert judged.stdout == ""
    assert judged.stderr == (
        "error: the call document does not parse as strict JSON\n"
    )


def test_the_exceptions_form_one_family():
    assert issubclass(ironpost.IronpostError, Exception)
    for cls in (
        ironpost.CallerError,
        ironpost.LogAppendError,
        ironpost.LogCorruptionError,
    ):
        assert issubclass(cls, ironpost.IronpostError)


def judge_policy():
    return {
        "format": "ironpost-policy/1",
        "default": "deny",
        "judgment": {"model": "jev-1.13.0", "threshold": 0.75, "escalation": "queue"},
        "rules": [
            {
                "id": "judge-shell",
                "kind": "shell",
                "action": "judge",
                "reason": "shell calls whose safety turns on the stated task",
                "match": {"argv0": {"glob": "*"}},
            }
        ],
    }


def verdict_reply(choice, probabilities):
    return json.dumps(
        {
            "model": "jev-1.13.0",
            "answers": {
                "verdict": {
                    "type": "choice",
                    "choice": choice,
                    "confidence": 0.5,
                    "probabilities": probabilities,
                },
                "risk": {"type": "score", "score": 3.2, "probabilities": {}},
            },
            "usage": {"input_tokens": 10, "output_tokens": 5},
        }
    )


def test_a_callable_transport_carries_a_referral(tmp_path):
    seen = []

    def transport(request):
        seen.append(request)
        return verdict_reply(
            "allow", {"allow": 0.93, "deny": 0.03, "escalate": 0.03, "other": 0.01}
        )

    log = tmp_path / "audit.jsonl"
    decision = ironpost.check(
        judge_policy(),
        {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]},
        log,
        AT,
        transport=transport,
    )
    assert len(seen) == 1
    assert seen[0]["model"] == "jev-1.13.0"
    assert "The referring rule is judge-shell." in seen[0]["state"]
    assert decision["format"] == "ironpost-decision/2"
    assert decision["decision"] == "allow"
    assert decision["source"] == {"rule": "judge-shell", "type": "model"}
    assert decision["model"]["verdict"] == "allow"
    assert decision["model"]["confidence"] == 0.93
    assert decision["model"]["risk_score"] == 4.2
    assert decision["model"]["fallback"] == "none"
    assert decision["model"]["failure"] is None
    assert ironpost.read_log(log) == [decision]


def test_a_failing_callable_lands_on_the_transport_fallback(tmp_path):
    def raising(request):
        raise RuntimeError("the judge is unreachable")

    def not_text(request):
        return {"verdict": "allow"}

    call = {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]}
    for name, transport in [("raising", raising), ("not-text", not_text)]:
        log = tmp_path / f"{name}.jsonl"
        decision = ironpost.check(
            judge_policy(), call, log, AT, transport=transport
        )
        assert decision["format"] == "ironpost-decision/2"
        assert decision["decision"] == "escalate"
        assert decision["model"]["fallback"] == "transport"
        assert decision["model"]["failure"] == "transport"
        assert decision["model"]["verdict"] is None
        assert ironpost.read_log(log) == [decision]


def test_a_referral_with_no_transport_lands_on_the_no_transport_fallback(tmp_path):
    log = tmp_path / "audit.jsonl"
    decision = ironpost.check(
        judge_policy(),
        {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]},
        log,
        AT,
    )
    assert decision["format"] == "ironpost-decision/2"
    assert decision["decision"] == "escalate"
    assert decision["model"]["fallback"] == "no transport"
    assert decision["model"]["failure"] == "no transport"
    assert decision["model"]["verdict"] is None
    assert ironpost.read_log(log) == [decision]


def test_a_callable_raising_process_control_interrupt_propagates_without_appending(tmp_path):
    def interrupting(request):
        raise KeyboardInterrupt("operator interrupted consultation")

    def exiting(request):
        raise SystemExit(7)

    call = {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]}
    int_log = tmp_path / "interrupted.jsonl"
    with pytest.raises(KeyboardInterrupt):
        ironpost.check(judge_policy(), call, int_log, AT, transport=interrupting)
    assert not int_log.exists()

    exit_log = tmp_path / "exited.jsonl"
    with pytest.raises(SystemExit) as exc_info:
        ironpost.check(judge_policy(), call, exit_log, AT, transport=exiting)
    assert exc_info.value.code == 7
    assert not exit_log.exists()


def scored_reply(wire_score):
    return json.dumps(
        {
            "model": "jev-1.13.0",
            "answers": {
                "verdict": {
                    "type": "choice",
                    "choice": "allow",
                    "confidence": 0.5,
                    "probabilities": {
                        "allow": 0.93,
                        "deny": 0.03,
                        "escalate": 0.03,
                        "other": 0.01,
                    },
                },
                "risk": {"type": "score", "score": wire_score, "probabilities": {}},
            },
            "usage": {"input_tokens": 10, "output_tokens": 5},
        }
    )


def test_audit_log_returns_the_report_over_a_built_log(tmp_path):
    log = tmp_path / "audit.jsonl"
    call = {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]}
    low = ironpost.check(
        judge_policy(), call, log, AT, transport=lambda request: scored_reply(3.2)
    )
    high = ironpost.check(
        judge_policy(), call, log, AT, transport=lambda request: scored_reply(8.0)
    )
    plain = ironpost.check(
        fixture("policy-full.json"), fixture("call-shell-allow.json"), log, AT
    )
    assert low["model"]["risk_score"] == 4.2
    assert high["model"]["risk_score"] == 9.0
    assert plain["format"] == "ironpost-decision/1"
    before = log.read_bytes()
    report = ironpost.audit_log(log, 5)
    assert log.read_bytes() == before
    assert report["format"] == "ironpost-audit/1"
    assert report["requested"] == 5
    assert report["returned"] == 2
    assert report["counts"] == {
        "lines": 3,
        "ranked": 2,
        "scored_not_allowed": 0,
        "unscored": 0,
        "first_format": 1,
    }
    assert [entry["rank"] for entry in report["sample"]] == [1, 2]
    assert [entry["line"] for entry in report["sample"]] == [2, 1]
    assert [entry["risk_score"] for entry in report["sample"]] == [9.0, 4.2]
    assert report["sample"][0]["record"] == high
    assert report["sample"][1]["record"] == low
    with pytest.raises(ironpost.CallerError) as refused:
        ironpost.audit_log(log, 0)
    assert str(refused.value) == "the sample size must stand at one or above"


def test_audit_log_clamps_sizes_beyond_the_machine_range(tmp_path):
    log = tmp_path / "audit.jsonl"
    call = {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]}
    ironpost.check(
        judge_policy(), call, log, AT, transport=lambda request: scored_reply(3.2)
    )
    ironpost.check(
        judge_policy(), call, log, AT, transport=lambda request: scored_reply(8.0)
    )
    ironpost.check(
        fixture("policy-full.json"), fixture("call-shell-allow.json"), log, AT
    )
    for size in [2**63, 2**64]:
        report = ironpost.audit_log(log, size)
        assert report["requested"] == size
        assert report["returned"] == 2
        assert report["counts"]["ranked"] == 2
        assert [entry["line"] for entry in report["sample"]] == [2, 1]
        assert [entry["risk_score"] for entry in report["sample"]] == [9.0, 4.2]
    with pytest.raises(ironpost.CallerError) as refused:
        ironpost.audit_log(log, -(2**63))
    assert str(refused.value) == "the sample size must stand at one or above"


def test_audit_log_raises_the_corruption_class_over_a_corrupt_log(tmp_path):
    log = tmp_path / "audit.jsonl"
    ironpost.check(
        fixture("policy-full.json"), fixture("call-shell-allow.json"), log, AT
    )
    lines = log.read_text(encoding="utf-8").splitlines()
    lines.append(lines[0].replace('"allow"', '"rewrite"', 1))
    log.write_text("\n".join(lines) + "\n", encoding="utf-8")
    with pytest.raises(ironpost.LogCorruptionError) as refused:
        ironpost.audit_log(log, 2)
    assert str(refused.value).startswith("the audit log is corrupt at line 2,")
    result = run_cli("audit", "--log", str(log), "--sample", "2")
    assert result.returncode == 1
    assert result.stdout == ""
    assert result.stderr.strip() == f"error: {refused.value}"


def test_the_digit_bound_holds_at_its_edge_through_the_binding(tmp_path):
    log = tmp_path / "audit.jsonl"
    policy = fixture("policy-full.json")
    at_the_bound = {
        "format": "ironpost-call/1",
        "kind": "network",
        "method": "GET",
        "host": "example.com",
        "port": 10**4299,
    }
    decision = ironpost.check(policy, at_the_bound, log, AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {"type": "malformed"}
    past_the_bound = dict(at_the_bound, port=10**4300)
    with pytest.raises(ironpost.CallerError) as refused:
        ironpost.check(policy, past_the_bound, log, AT)
    assert str(refused.value) == "the document carries an integer too wide to parse"
    negative_at_the_bound = dict(at_the_bound, port=-(10**4299))
    decision = ironpost.check(policy, negative_at_the_bound, log, AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {"type": "malformed"}
    negative_past_the_bound = dict(at_the_bound, port=-(10**4300))
    with pytest.raises(ironpost.CallerError) as refused:
        ironpost.check(policy, negative_past_the_bound, log, AT)
    assert str(refused.value) == "the document carries an integer too wide to parse"


def test_the_depth_bound_holds_at_its_edge_through_the_binding(tmp_path):
    log = tmp_path / "audit.jsonl"
    policy = fixture("policy-full.json")

    def nested(levels):
        value = 1
        for _ in range(levels):
            value = [value]
        return value

    decision = ironpost.check(policy, nested(1000), log, AT)
    assert decision["decision"] == "deny"
    assert decision["source"] == {"type": "malformed"}
    with pytest.raises(ironpost.CallerError) as refused:
        ironpost.check(policy, nested(1001), log, AT)
    assert str(refused.value) == "the document nests too deeply to parse"


def test_pc35_default_model_and_provider_codecs(tmp_path):
    assert ironpost.DEFAULT_JUDGE_MODEL == "jev-1.14.0"
    assert ironpost.JUDGE_MODELS == (
        "jev-1.14.0",
        "jev-1.13.0",
        "gemini-decision-1",
        "gpt-6-luna",
        "gpt-oss-safeguard-120b",
        "gpt-oss-safeguard-20b",
        "pplx-decider-v1.3",
        "pplx-decider-latest",
        "pplx-decider-flash-v1.3",
        "pplx-decider-flash-latest",
        "@cf/cloudflare/clef",
        "@cf/cloudflare/clef-flash",
        "clef",
        "clef-flash",
    )

    omitted_policy = {
        "format": "ironpost-policy/1",
        "default": "deny",
        "judgment": {"threshold": 0.75, "escalation": "queue"},
        "rules": [
            {
                "id": "judge-shell",
                "kind": "shell",
                "action": "judge",
                "reason": "shell calls whose safety turns on the stated task",
                "match": {"argv0": {"glob": "*"}},
            }
        ],
    }
    captured = []

    def google_transport(request):
        captured.append(request)
        wire_str = ironpost.format_provider_request(request, provider="google")
        wire = json.loads(wire_str)
        assert wire["input"] == request["state"]
        assert len(wire["questions"]["risk"]["criteria"]) == 10
        raw_google = json.dumps(
            {
                "answers": {
                    "verdict": {
                        "choice": "allow",
                        "probabilities": {
                            "allow": 0.9,
                            "deny": 0.04,
                            "escalate": 0.04,
                            "other": 0.02,
                        },
                    },
                    "risk": {"score": 1.5, "legend": ["a", "b"]},
                }
            }
        )
        return ironpost.normalize_provider_reply(
            raw_google, provider="google", model=request["model"]
        )

    log = tmp_path / "pc35.jsonl"
    decision = ironpost.check(
        omitted_policy,
        {"format": "ironpost-call/1", "kind": "shell", "argv": ["ls"]},
        log,
        AT,
        transport=google_transport,
    )
    assert len(captured) == 1
    assert captured[0]["model"] == "jev-1.14.0"
    assert decision["decision"] == "allow"
    assert decision["model"]["model"] == "jev-1.14.0"
    assert decision["model"]["risk_score"] == 2.5

    assert ironpost.detect_provider("jev-1.14.0") == "typesafe"
    assert ironpost.detect_provider("gemini-decision-1") == "google"
    assert ironpost.detect_provider("gpt-6-luna") == "openai"
    assert ironpost.detect_provider("pplx-decider-v1.3") == "perplexity"
    assert ironpost.detect_provider("@cf/cloudflare/clef") == "cloudflare"
    assert ironpost.detect_provider("clef-preview") == "cloudflare"

    with pytest.raises(ironpost.CallerError):
        ironpost.format_provider_request(captured[0], provider="unknown")
    with pytest.raises(ironpost.CallerError):
        ironpost.normalize_provider_reply(
            '{"success": false}', provider="cloudflare", model="clef"
        )
    with pytest.raises(ironpost.CallerError):
        ironpost.normalize_provider_reply(
            "\ud800", provider="typesafe", model="jev-1.14.0"
        )
    with pytest.raises(ironpost.CallerError):
        ironpost.detect_provider("\ud800")


def test_pc36_path2_matching_through_the_binding(tmp_path):
    policy = {
        "format": "ironpost-policy/1",
        "default": "allow",
        "rules": [
            {
                "id": "deny-etc-move",
                "kind": "file",
                "action": "deny",
                "reason": "no moving files into etc",
                "match": {"path2": {"prefix": "/etc/"}},
            }
        ],
    }
    log = tmp_path / "pc36.jsonl"
    denied = ironpost.check(
        policy,
        {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "move",
            "path": "/work/draft.conf",
            "path2": "/work/../etc/hosts",
        },
        log,
        AT,
    )
    assert denied["decision"] == "deny"
    assert denied["source"] == {"type": "rule", "rule": "deny-etc-move"}

    allowed_read = ironpost.check(
        policy,
        {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "read",
            "path": "/etc/hosts",
        },
        log,
        AT,
    )
    assert allowed_read["decision"] == "allow"
    assert allowed_read["source"] == {"type": "default"}


def test_pc37_version_and_pep561_type_stubs(tmp_path):
    import ast
    import subprocess
    import sys
    import zipfile

    # Mechanical consequence of obligation PC-40 advancing package version to 0.3.0.
    assert ironpost.__version__ == "0.3.0"
    assert "__version__" in ironpost.__all__
    pkg_dir = Path(ironpost.__file__).resolve().parent
    assert (pkg_dir / "py.typed").is_file()
    stub_path = pkg_dir / "__init__.pyi"
    assert stub_path.is_file()

    repo_root = Path(__file__).resolve().parents[1]
    wheel_dir = tmp_path / "wheels"
    wheel_dir.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            sys.executable,
            "-m",
            "maturin",
            "build",
            "--offline",
            "--locked",
            "--out",
            str(wheel_dir),
            "--manifest-path",
            str(repo_root / "bindings" / "Cargo.toml"),
        ],
        cwd=str(repo_root),
        check=True,
    )
    # Mechanical consequence of obligation PC-40 advancing wheel version to 0.3.0.
    wheels = list(wheel_dir.glob("ironpost-0.3.0-*.whl"))
    assert len(wheels) == 1, wheels
    with zipfile.ZipFile(wheels[0]) as zf:
        names = set(zf.namelist())
        for req in (
            "ironpost/__init__.py",
            "ironpost/py.typed",
            "ironpost/__init__.pyi",
        ):
            assert req in names, names
        assert any(n.endswith("/LICENSE") or n == "LICENSE" for n in names), names
        stub_text = zf.read("ironpost/__init__.pyi").decode("utf-8")

    assert "request: str | dict[str, Any]" in stub_text
    tree = ast.parse(stub_text)
    declared = set()
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            declared.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            declared.add(node.target.id)
    assert declared - {"__all__"} == set(ironpost.__all__)
    for name in ironpost.__all__:
        assert hasattr(ironpost, name), name


def test_pc42_validate_policy_and_explain(tmp_path):
    starter = json.loads(
        (REPO_ROOT / "examples" / "policies" / "coding_agent_policy.json").read_text(
            encoding="utf-8"
        )
    )
    summary = ironpost.validate_policy(starter)
    assert summary["format"] == "ironpost-policy-summary/1"
    assert summary["default"] == "deny"
    assert summary["rule_count"] == 27
    assert summary["warnings"] == []

    with pytest.raises(ironpost.CallerError):
        ironpost.validate_policy({"format": "ironpost-policy/1", "default": "deny"})

    traversal_call = {
        "format": "ironpost-call/1",
        "kind": "file",
        "operation": "read",
        "path": "/work/../etc/passwd",
    }
    report = ironpost.explain(starter, traversal_call, AT)
    assert report["format"] == "ironpost-explain/1"
    assert report["winning_stage"] == "deny_rule"
    assert report["decision"]["decision"] == "deny"
    assert report["deny_matches"] == ["deny-parent-mid"]
    assert report["shadowed_rules"] == ["allow-work-read"]
    assert report["normalized"]["path_norm"] == "/etc/passwd"
    assert list(tmp_path.iterdir()) == []

    shell_call = {
        "format": "ironpost-call/1",
        "kind": "shell",
        "argv": ["cargo", "test"],
    }
    reply = json.dumps(
        {
            "model": "jev-1.14.0",
            "answers": {
                "verdict": {
                    "type": "choice",
                    "choice": "allow",
                    "confidence": 0.93,
                    "probabilities": {
                        "allow": 0.93,
                        "deny": 0.03,
                        "escalate": 0.03,
                        "other": 0.01,
                    },
                },
                "risk": {"type": "score", "score": 3.2, "probabilities": {}},
            },
            "usage": {"input_tokens": 10, "output_tokens": 5},
        }
    )
    judged = ironpost.explain(starter, shell_call, AT, transport=lambda _req: reply)
    assert judged["winning_stage"] == "model"
    assert judged["decision"]["decision"] == "allow"
    assert judged["decision"]["format"] == "ironpost-decision/2"



