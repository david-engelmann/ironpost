#!/usr/bin/env python3
"""Standalone Claude Code PreToolUse hook powered by ironpost.

Reads a Claude Code PreToolUse JSON event from standard input, maps the
proposed tool call into an ironpost-call/1 document, invokes `ironpost check`,
and prints a Claude Code hookSpecificOutput JSON response on standard output.
Fails closed (`permissionDecision: "deny"`) on malformed input or gate errors.
"""

from __future__ import annotations

import argparse
import json
import os
import shlex
import subprocess
import sys
from pathlib import Path
from typing import Any

SHELL_META = ("|", "&&", "||", ";", ">", "<", "$(", "`", "\n", "&")


def strict_json_loads(raw: str) -> Any:
    def reject_dup_keys(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
        obj: dict[str, Any] = {}
        for key, value in pairs:
            if key in obj:
                raise ValueError(f"duplicate JSON key: {key}")
            obj[key] = value
        return obj

    def reject_non_finite(constant: str) -> Any:
        raise ValueError(f"non-finite JSON constant: {constant}")

    return json.loads(
        raw,
        object_pairs_hook=reject_dup_keys,
        parse_constant=reject_non_finite,
    )


def hook_response(
    decision: str,
    reason: str,
    updated_input: dict[str, Any] | None = None,
) -> dict[str, Any]:
    specific: dict[str, Any] = {
        "hookEventName": "PreToolUse",
        "permissionDecision": decision,
        "permissionDecisionReason": reason,
    }
    if updated_input is not None:
        specific["updatedInput"] = updated_input
    return {"hookSpecificOutput": specific}


def map_tool_to_call(tool_name: str, tool_input: dict[str, Any]) -> dict[str, Any]:
    if tool_name == "Bash":
        command = tool_input.get("command")
        if not isinstance(command, str) or not command.strip():
            return {"format": "ironpost-call/1", "kind": "shell", "argv": []}
        if any(tok in command for tok in SHELL_META):
            argv = ["sh", "-c", command]
        else:
            try:
                argv = shlex.split(command) or ["sh", "-c", command]
            except ValueError:
                argv = ["sh", "-c", command]
        call: dict[str, Any] = {
            "format": "ironpost-call/1",
            "kind": "shell",
            "argv": argv,
        }
        cwd = tool_input.get("cwd")
        if isinstance(cwd, str) and cwd:
            call["cwd"] = cwd
        return call

    if tool_name == "Read":
        path = tool_input.get("file_path", "")
        return {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "read",
            "path": path,
        }

    if tool_name in ("Write", "Edit", "MultiEdit"):
        path = tool_input.get("file_path", "")
        return {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "write",
            "path": path,
        }

    if tool_name in ("Glob", "Grep", "LS"):
        path = tool_input.get("path") or "."
        return {
            "format": "ironpost-call/1",
            "kind": "file",
            "operation": "list",
            "path": path,
        }

    if tool_name == "WebFetch":
        url = tool_input.get("url", "")
        return {
            "format": "ironpost-call/1",
            "kind": "network",
            "method": "GET",
            "url": url,
        }

    return {
        "format": "ironpost-call/1",
        "kind": "shell",
        "argv": [f"tool:{tool_name}"],
    }


def apply_rewrite_to_input(
    tool_name: str,
    original_input: dict[str, Any],
    rewritten_call: dict[str, Any],
) -> dict[str, Any]:
    updated = dict(original_input)
    kind = rewritten_call.get("kind")
    if kind == "file" and isinstance(rewritten_call.get("path"), str):
        if tool_name in ("Glob", "Grep", "LS"):
            updated["path"] = rewritten_call["path"]
        else:
            updated["file_path"] = rewritten_call["path"]
    elif kind == "shell" and isinstance(rewritten_call.get("argv"), list):
        updated["command"] = " ".join(
            shlex.quote(str(part)) for part in rewritten_call["argv"]
        )
    elif kind == "network":
        host = rewritten_call.get("host")
        port = rewritten_call.get("port")
        if isinstance(host, str) and isinstance(port, int):
            scheme = "https" if port == 443 else "http"
            updated["url"] = f"{scheme}://{host}:{port}/"
    return updated


def evaluate_hook(
    payload_raw: str,
    policy_path: str,
    log_path: str,
    ironpost_bin: str,
    judge_cmd: str | None = None,
) -> dict[str, Any]:
    try:
        payload = strict_json_loads(payload_raw)
    except Exception as exc:
        return hook_response("deny", f"ironpost hook failed closed on invalid stdin JSON: {exc}")

    if not isinstance(payload, dict):
        return hook_response("deny", "ironpost hook failed closed: stdin payload must be an object")

    tool_name = payload.get("tool_name")
    tool_input = payload.get("tool_input")
    if not isinstance(tool_name, str) or not isinstance(tool_input, dict):
        return hook_response(
            "deny",
            "ironpost hook failed closed: missing tool_name or tool_input",
        )

    call_doc = map_tool_to_call(tool_name, tool_input)
    cmd = [ironpost_bin, "check", "--policy", policy_path, "--log", log_path]
    if judge_cmd:
        cmd.extend(["--judge", judge_cmd])

    try:
        proc = subprocess.run(
            cmd,
            input=json.dumps(call_doc, separators=(",", ":")),
            capture_output=True,
            text=True,
            timeout=35,
        )
    except Exception as exc:
        return hook_response("deny", f"ironpost hook failed closed: {exc}")

    if proc.returncode not in (0, 1):
        err = proc.stderr.strip() or f"ironpost exited {proc.returncode}"
        return hook_response("deny", f"ironpost hook failed closed: {err}")

    try:
        decision = strict_json_loads(proc.stdout)
    except Exception as exc:
        return hook_response("deny", f"ironpost hook failed closed on invalid gate reply: {exc}")

    outcome = decision.get("decision")
    reason = decision.get("reason") or f"ironpost {outcome}"
    if outcome == "allow":
        return hook_response("allow", reason)
    if outcome == "rewrite":
        rewritten = decision.get("rewritten_call") or {}
        updated = apply_rewrite_to_input(tool_name, tool_input, rewritten)
        return hook_response("allow", f"{reason} (rewritten by ironpost)", updated)
    if outcome == "escalate":
        return hook_response("ask", f"{reason} (ironpost escalated for human approval)")
    return hook_response("deny", reason)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--policy",
        default=os.environ.get(
            "IRONPOST_POLICY", "examples/policies/coding_agent_policy.json"
        ),
    )
    parser.add_argument(
        "--log",
        default=os.environ.get("IRONPOST_LOG", "ironpost-hook-audit.jsonl"),
    )
    parser.add_argument(
        "--ironpost-bin",
        default=os.environ.get("IRONPOST_BIN", "ironpost"),
    )
    parser.add_argument(
        "--judge",
        default=os.environ.get("IRONPOST_JUDGE"),
    )
    args = parser.parse_args()

    Path(args.log).parent.mkdir(parents=True, exist_ok=True)
    try:
        raw_stdin = sys.stdin.buffer.read().decode("utf-8", errors="strict")
    except UnicodeDecodeError as exc:
        print(
            json.dumps(
                hook_output("deny", f"ironpost hook refused non-UTF-8 payload: {exc}"),
                separators=(",", ":"),
            )
        )
        return 0
    response = evaluate_hook(
        raw_stdin,
        args.policy,
        args.log,
        args.ironpost_bin,
        args.judge,
    )
    print(json.dumps(response, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
