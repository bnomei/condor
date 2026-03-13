#!/usr/bin/env python3
"""Run or preview one bounded Codex loop cycle."""

from __future__ import annotations

import argparse
import json
import subprocess
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

DEFAULT_RUNNER_CONFIG: dict[str, Any] = {
    "owner": "codex",
    "auto_commit": False,
    "packet": {
        "results_tail": 5,
    },
    "evaluator": {
        "fast_gates": [
            "cargo test",
            "cargo check --benches --examples",
        ],
        "measure": {
            "command": "cargo bench --bench baseline 'bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128'",
            "profile": "criterion-smoke",
            "metadata": {
                "benchmark_id": "bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128",
            },
        },
    },
}


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def read_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, payload: dict[str, Any]) -> None:
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


def append_result(results_path: Path, payload: dict[str, Any]) -> None:
    with results_path.open("a", encoding="utf-8") as handle:
        handle.write(json.dumps(payload) + "\n")


def delete_file_if_exists(path: Path) -> None:
    try:
        path.unlink()
    except FileNotFoundError:
        return


def merge_dict(base: dict[str, Any], override: dict[str, Any]) -> dict[str, Any]:
    merged = dict(base)
    for key, value in override.items():
        current = merged.get(key)
        if isinstance(current, dict) and isinstance(value, dict):
            merged[key] = merge_dict(current, value)
        else:
            merged[key] = value
    return merged


def load_runner_config(repo_root: Path, loop_id: str) -> tuple[dict[str, Any], Path | None]:
    config_path = repo_root / "loops" / loop_id / "runner.json"
    config = DEFAULT_RUNNER_CONFIG
    if config_path.exists():
        override = json.loads(config_path.read_text(encoding="utf-8"))
        config = merge_dict(config, override)
        return config, config_path
    return config, None


def next_cycle_id(state_path: Path) -> str:
    state = read_json(state_path)
    cycle_number = int(state.get("current_cycle", 0)) + 1
    return f"C{cycle_number:03d}"


def reserve_cycle(
    state_path: Path,
    owner: str,
    packet_path: Path,
    report_path: Path,
) -> tuple[dict[str, Any], str]:
    state = read_json(state_path)
    cycle_number = int(state.get("current_cycle", 0)) + 1
    cycle_id = f"C{cycle_number:03d}"
    started_at = utc_now()
    state["current_cycle"] = cycle_number
    state["updated_at"] = started_at
    state["active_cycle"] = {
        "cycle_id": cycle_id,
        "owner": owner,
        "started_at": started_at,
        "packet_path": str(packet_path),
        "report_path": str(report_path),
    }
    write_json(state_path, state)
    return state, cycle_id


def clear_active_cycle(
    state_path: Path,
    summary: str | None = None,
    state_updates: dict[str, Any] | None = None,
) -> None:
    state = read_json(state_path)
    state["active_cycle"] = None
    state["updated_at"] = utc_now()
    if summary:
        state["best_result"] = {
            "cycle_id": f"C{int(state['current_cycle']):03d}",
            "summary": summary,
        }
    if isinstance(state_updates, dict):
        status_update = state_updates.get("status")
        if status_update is not None:
            state["status"] = status_update

        next_action_update = state_updates.get("next_action")
        if next_action_update is not None:
            state["next_action"] = next_action_update

        latest_baseline_update = state_updates.get("latest_baseline")
        if latest_baseline_update is not None:
            latest_baseline = dict(latest_baseline_update)
            if latest_baseline.get("cycle_id") is None:
                latest_baseline["cycle_id"] = f"C{int(state['current_cycle']):03d}"
            state["latest_baseline"] = latest_baseline
    write_json(state_path, state)


def restore_state(state_path: Path, snapshot: dict[str, Any]) -> None:
    write_json(state_path, snapshot)


def run_command(command: list[str], cwd: Path, stdin_text: str | None = None) -> None:
    subprocess.run(command, cwd=cwd, check=True, text=True, input=stdin_text)


def run_command_quiet(command: list[str], cwd: Path) -> None:
    subprocess.run(
        command,
        cwd=cwd,
        check=True,
        text=True,
        stdout=subprocess.DEVNULL,
    )


def normalize_keyed_entries(
    entries: list[dict[str, Any]] | dict[str, Any],
    *,
    value_key: str,
) -> dict[str, Any]:
    if isinstance(entries, dict):
        return entries
    normalized: dict[str, Any] = {}
    for entry in entries:
        normalized[str(entry["key"])] = entry[value_key]
    return normalized


def normalize_completion_report(report: dict[str, Any]) -> dict[str, Any]:
    normalized = dict(report)
    normalized["metrics"] = normalize_keyed_entries(report["metrics"], value_key="value")
    normalized["artifacts"] = normalize_keyed_entries(report["artifacts"], value_key="path")
    return normalized


def validate_loop_state(loop_id: str, state: dict[str, Any], allow_paused: bool) -> None:
    status = state.get("status", "unknown")
    if status in {"paused", "blocked"} and not allow_paused:
        raise SystemExit(
            f"loop '{loop_id}' is {status}; rerun with --allow-paused to launch a real cycle"
        )


def build_result_record(
    loop_id: str,
    cycle_id: str,
    owner: str,
    started_at: str,
    completed_at: str,
    state: dict[str, Any],
    report: dict[str, Any],
) -> dict[str, Any]:
    return {
        "loop_id": loop_id,
        "cycle_id": cycle_id,
        "kind": state.get("kind", "explore"),
        "status": "completed",
        "recommendation": report["recommendation"],
        "started_at": started_at,
        "completed_at": completed_at,
        "owner": owner,
        "hypothesis": report["hypothesis"],
        "action_summary": report["action_summary"],
        "mutable_surfaces": report["mutable_surfaces"],
        "resource_locks": report["resource_locks"],
        "baseline": report["baseline"],
        "candidate": report["candidate"],
        "metrics": report["metrics"],
        "artifacts": report["artifacts"],
        "emitted_spec": report["emitted_spec"],
        "notes": report["notes"],
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo-root", default=".")
    parser.add_argument("--loop", required=True)
    parser.add_argument("--packet-out", default=None)
    parser.add_argument("--report-path", default=None)
    parser.add_argument("--schema-path", default="scripts/loop_completion_report.schema.json")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--allow-paused", action="store_true")
    args = parser.parse_args()

    repo_root = Path(args.repo_root).resolve()
    loop_root = repo_root / "loops" / args.loop
    state_path = loop_root / "state.json"
    results_path = loop_root / "results.jsonl"
    config, runner_path = load_runner_config(repo_root, args.loop)

    packet_out = Path(args.packet_out) if args.packet_out else loop_root / "handoff.md"
    report_path = Path(args.report_path) if args.report_path else loop_root / "artifacts" / "PENDING-completion-report.json"
    schema_path = Path(args.schema_path)
    owner = str(config.get("owner", "codex"))
    auto_commit = bool(config.get("auto_commit", False))
    results_tail = int(config.get("packet", {}).get("results_tail", 5))

    cycle_id = next_cycle_id(state_path)
    if report_path.name == "PENDING-completion-report.json":
        report_path = loop_root / "artifacts" / f"{cycle_id}-completion-report.json"
    staged_report_path = report_path.parent / f".{report_path.name}.tmp"

    packet_build_command = [
        "python3",
        "scripts/loop_packet.py",
        "--repo-root",
        str(repo_root),
        "--loop",
        args.loop,
        "--results-tail",
        str(results_tail),
        "--output",
        str(packet_out),
    ]
    packet_validate_command = [
        "python3",
        "scripts/loop_packet.py",
        "--repo-root",
        str(repo_root),
        "--loop",
        args.loop,
        "--results-tail",
        str(results_tail),
    ]
    worker_command = [
        "codex",
        "exec",
        "--full-auto",
        "-C",
        str(repo_root),
        "--output-schema",
        str(schema_path),
        "-o",
        str(staged_report_path),
        "-",
    ]

    state_snapshot = read_json(state_path)

    if args.dry_run:
        run_command_quiet(packet_validate_command, repo_root)
        print(
            json.dumps(
                {
                    "loop_id": args.loop,
                    "loop_state": state_snapshot.get("status"),
                    "cycle_id": cycle_id,
                    "packet_path": str(packet_out),
                    "report_path": str(report_path),
                    "staged_report_path": str(staged_report_path),
                    "schema_path": str(schema_path),
                    "runner_config_path": (
                        str(runner_path.relative_to(repo_root)) if runner_path else None
                    ),
                    "owner": owner,
                    "auto_commit": auto_commit,
                    "packet_command": packet_build_command,
                    "codex_command": worker_command,
                }
            )
        )
        return

    validate_loop_state(args.loop, state_snapshot, args.allow_paused)

    report_path.parent.mkdir(parents=True, exist_ok=True)
    reserved_state, cycle_id = reserve_cycle(state_path, owner, packet_out, report_path)
    run_command(packet_build_command, repo_root)
    packet_text = packet_out.read_text(encoding="utf-8")
    delete_file_if_exists(staged_report_path)

    try:
        run_command(worker_command, repo_root, stdin_text=packet_text)
        report = normalize_completion_report(read_json(staged_report_path))
    except (json.JSONDecodeError, subprocess.CalledProcessError):
        delete_file_if_exists(staged_report_path)
        restore_state(state_path, state_snapshot)
        raise
    staged_report_path.replace(report_path)
    started_at = reserved_state["active_cycle"]["started_at"]
    completed_at = utc_now()
    result_record = build_result_record(
        args.loop,
        cycle_id,
        owner,
        started_at,
        completed_at,
        reserved_state,
        report,
    )

    append_result(results_path, result_record)
    clear_active_cycle(
        state_path,
        summary=report.get("summary"),
        state_updates=report.get("state_updates"),
    )

    print(
        json.dumps(
            {
                "status": "ok",
                "loop_id": args.loop,
                "cycle_id": cycle_id,
                "report_path": str(report_path),
                "result_record_path": str(results_path),
            }
        )
    )


if __name__ == "__main__":
    main()
