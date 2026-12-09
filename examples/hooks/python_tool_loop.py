#!/usr/bin/env python3
"""Minimal Python agent tool-call dispatcher using the ironpost Python binding.

Demonstrates how a custom Python agent harness checks every proposed tool call
against examples/policies/coding_agent_policy.json before dispatching execution.
"""

from __future__ import annotations

import json
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import ironpost


def dispatch_tool_call(
    policy: dict[str, Any],
    proposed_call: dict[str, Any],
    audit_log_path: Path,
) -> dict[str, Any]:
    now = datetime.now(timezone.utc).isoformat()
    decision = ironpost.check(policy, proposed_call, audit_log_path, now)
    outcome = decision["decision"]

    if outcome == "allow":
        return {"executed": True, "call": proposed_call, "decision": decision}
    if outcome == "rewrite":
        return {
            "executed": True,
            "call": decision["rewritten_call"],
            "decision": decision,
        }
    return {"executed": False, "call": None, "decision": decision}


def main() -> int:
    repo_root = Path(__file__).resolve().parents[2]
    policy = json.loads(
        (repo_root / "examples" / "policies" / "coding_agent_policy.json").read_text(
            encoding="utf-8"
        )
    )
    summary = ironpost.validate_policy(policy)
    print(f"policy validated: {summary['rule_count']} rules, warnings={summary['warnings']}")

    calls = [
        {"format": "ironpost-call/1", "kind": "file", "operation": "read", "path": "/work/src/lib.rs"},
        {"format": "ironpost-call/1", "kind": "file", "operation": "write", "path": "/work/out/report.txt"},
        {"format": "ironpost-call/1", "kind": "file", "operation": "read", "path": "/work/../etc/shadow"},
    ]

    with tempfile.TemporaryDirectory() as tmp:
        log_path = Path(tmp) / "audit.jsonl"
        for call in calls:
            result = dispatch_tool_call(policy, call, log_path)
            print(result["decision"]["decision"], "->", result["call"])
        print("audit records:", len(ironpost.read_log(log_path)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
