#!/usr/bin/env python3
"""Run the repo's loop portfolio one bounded cycle at a time."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any

DEFAULT_ORCHESTRATOR_CONFIG: dict[str, Any] = {
    "decision_policy": {
        "keep": "switch",
        "revert": "stay",
        "blocked": "switch",
        "emit-spec": "switch",
    },
    "eligible_statuses": ["ready"],
    "sleep_seconds": 2.0,
}


@dataclass
class LoopContext:
    loop_id: str
    state: dict[str, Any]
    runner_config: dict[str, Any]

    @property
    def status(self) -> str:
        return str(self.state.get("status", "unknown"))

    @property
    def orchestrator_config(self) -> dict[str, Any]:
        return merge_dict(
            DEFAULT_ORCHESTRATOR_CONFIG,
            self.runner_config.get("orchestrator", {}),
        )


def merge_dict(base: dict[str, Any], override: dict[str, Any]) -> dict[str, Any]:
    merged = dict(base)
    for key, value in override.items():
        current = merged.get(key)
        if isinstance(current, dict) and isinstance(value, dict):
            merged[key] = merge_dict(current, value)
        else:
            merged[key] = value
    return merged


def load_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8"))


def load_runner_config(loop_root: Path) -> dict[str, Any]:
    runner_path = loop_root / "runner.json"
    if runner_path.exists():
        return load_json(runner_path)
    return {}


def discover_loop_ids(repo_root: Path, selected: list[str] | None) -> list[str]:
    if selected:
        return selected
    return sorted(path.parent.name for path in (repo_root / "loops").glob("*/state.json"))


def load_loop_contexts(repo_root: Path, loop_ids: list[str]) -> dict[str, LoopContext]:
    contexts: dict[str, LoopContext] = {}
    for loop_id in loop_ids:
        loop_root = repo_root / "loops" / loop_id
        contexts[loop_id] = LoopContext(
            loop_id=loop_id,
            state=load_json(loop_root / "state.json"),
            runner_config=load_runner_config(loop_root),
        )
    return contexts


def latest_result(repo_root: Path, loop_id: str) -> dict[str, Any] | None:
    results_path = repo_root / "loops" / loop_id / "results.jsonl"
    if not results_path.exists():
        return None
    lines = [line for line in results_path.read_text(encoding="utf-8").splitlines() if line.strip()]
    if not lines:
        return None
    return json.loads(lines[-1])


def parse_next_ready_loops(repo_root: Path) -> list[str]:
    handoff_path = repo_root / "loops" / "_handoff.md"
    if not handoff_path.exists():
        return []
    lines = handoff_path.read_text(encoding="utf-8").splitlines()
    in_section = False
    ready: list[str] = []
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("## "):
            if stripped == "## Next ready loops":
                in_section = True
                continue
            if in_section:
                break
        if not in_section:
            continue
        if stripped.startswith("- `") and "`" in stripped[3:]:
            ready.append(stripped.split("`", 2)[1])
    return ready


def ordered_loop_ids(repo_root: Path, loop_ids: list[str]) -> list[str]:
    preferred = parse_next_ready_loops(repo_root)
    ordered = [loop_id for loop_id in preferred if loop_id in loop_ids]
    ordered.extend(sorted(loop_id for loop_id in loop_ids if loop_id not in ordered))
    return ordered


def is_eligible(context: LoopContext, allow_paused: bool) -> bool:
    eligible_statuses = set(context.orchestrator_config.get("eligible_statuses", ["ready"]))
    if allow_paused:
        eligible_statuses.add("paused")
    return context.status in eligible_statuses


def next_in_rotation(current: str | None, eligible: list[str]) -> str:
    if not eligible:
        raise RuntimeError("no eligible loops available")
    if current not in eligible:
        return eligible[0]
    index = eligible.index(current)
    return eligible[(index + 1) % len(eligible)]


def decision_action(context: LoopContext, decision: str | None) -> str:
    policy = context.orchestrator_config.get("decision_policy", {})
    if decision is None:
        return "switch"
    return str(policy.get(decision, "switch"))


def select_loop(
    contexts: dict[str, LoopContext],
    loop_order: list[str],
    current_loop: str | None,
    current_decision: str | None,
    allow_paused: bool,
) -> tuple[str, str]:
    eligible = [loop_id for loop_id in loop_order if is_eligible(contexts[loop_id], allow_paused)]
    if not eligible:
        raise RuntimeError("no eligible loops available")

    if current_loop is None:
        return eligible[0], "initial"

    current_context = contexts[current_loop]
    action = decision_action(current_context, current_decision)
    if action == "stay" and current_loop in eligible:
        return current_loop, f"decision:{current_decision}->stay"

    return next_in_rotation(current_loop, eligible), f"decision:{current_decision or 'none'}->switch"


def extract_last_json_line(lines: list[str]) -> dict[str, Any]:
    for line in reversed(lines):
        stripped = line.strip()
        if not stripped:
            continue
        try:
            parsed = json.loads(stripped)
        except json.JSONDecodeError:
            continue
        if isinstance(parsed, dict):
            return parsed
    raise RuntimeError("no JSON payload found in loop runner output")


def run_loop_cycle(
    repo_root: Path,
    loop_id: str,
    *,
    dry_run: bool,
    allow_paused: bool,
) -> dict[str, Any]:
    command = ["python3", "scripts/loop_cycle.py", "--loop", loop_id]
    if dry_run:
        command.append("--dry-run")
    if allow_paused:
        command.append("--allow-paused")

    process = subprocess.Popen(
        command,
        cwd=repo_root,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    assert process.stdout is not None
    output_lines: list[str] = []
    for line in process.stdout:
        output_lines.append(line)
        sys.stdout.write(line)
        sys.stdout.flush()
    return_code = process.wait()
    if return_code != 0:
        raise subprocess.CalledProcessError(return_code, command)
    return extract_last_json_line(output_lines)


def latest_decision_for_step(repo_root: Path, loop_id: str) -> str | None:
    result = latest_result(repo_root, loop_id)
    if result is None:
        return None
    return result.get("recommendation")


def print_outer_event(payload: dict[str, Any]) -> None:
    print(json.dumps(payload), flush=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo-root", default=".")
    parser.add_argument("--loop", dest="loops", action="append")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--allow-paused", action="store_true")
    parser.add_argument("--max-cycles", type=int)
    parser.add_argument("--sleep-seconds", type=float)
    args = parser.parse_args()

    repo_root = Path(args.repo_root).resolve()
    loop_ids = discover_loop_ids(repo_root, args.loops)
    contexts = load_loop_contexts(repo_root, loop_ids)
    loop_order = ordered_loop_ids(repo_root, loop_ids)

    if args.dry_run and args.max_cycles is None:
        eligible_count = sum(1 for loop_id in loop_order if is_eligible(contexts[loop_id], args.allow_paused))
        max_cycles = max(eligible_count, 1)
    else:
        max_cycles = args.max_cycles

    current_loop: str | None = None
    current_decision: str | None = None
    cycles_run = 0

    while True:
        contexts = load_loop_contexts(repo_root, loop_ids)
        selected_loop, reason = select_loop(
            contexts,
            loop_order,
            current_loop,
            current_decision,
            args.allow_paused,
        )
        print_outer_event(
            {
                "type": "portfolio-selection",
                "loop_id": selected_loop,
                "reason": reason,
                "previous_loop": current_loop,
                "previous_decision": current_decision,
            }
        )

        payload = run_loop_cycle(
            repo_root,
            selected_loop,
            dry_run=args.dry_run,
            allow_paused=args.allow_paused,
        )
        decision = latest_decision_for_step(repo_root, selected_loop)
        print_outer_event(
            {
                "type": "portfolio-result",
                "loop_id": selected_loop,
                "dry_run": args.dry_run,
                "cycle_id": payload.get("cycle_id"),
                "decision": decision,
            }
        )

        current_loop = selected_loop
        current_decision = decision
        cycles_run += 1

        if max_cycles is not None and cycles_run >= max_cycles:
            break

        if args.dry_run:
            continue

        sleep_seconds = args.sleep_seconds
        if sleep_seconds is None:
            sleep_seconds = float(
                contexts[selected_loop].orchestrator_config.get("sleep_seconds", 2.0)
            )
        time.sleep(sleep_seconds)


if __name__ == "__main__":
    main()
