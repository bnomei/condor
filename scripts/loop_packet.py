#!/usr/bin/env python3
"""Build a loop-specific Codex packet from the repo control plane."""

from __future__ import annotations

import argparse
import json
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


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8").strip()


def tail_jsonl(path: Path, count: int) -> list[dict[str, Any]]:
    if not path.exists():
        return []
    lines = [line for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    selected = lines[-count:]
    return [json.loads(line) for line in selected]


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


def make_packet(repo_root: Path, loop_id: str, results_tail_override: int | None) -> str:
    loops_root = repo_root / "loops"
    loop_root = loops_root / loop_id
    handoff = read_text(loops_root / "_handoff.md")
    charter = read_text(loop_root / "charter.md")
    ledger = read_text(loop_root / "ledger.md")
    state = json.loads(read_text(loop_root / "state.json"))
    runner_config, runner_path = load_runner_config(repo_root, loop_id)
    results_tail = results_tail_override
    if results_tail is None:
        results_tail = int(runner_config.get("packet", {}).get("results_tail", 5))
    recent_results = tail_jsonl(loop_root / "results.jsonl", results_tail)

    next_cycle = int(state.get("current_cycle", 0)) + 1
    cycle_id = f"C{next_cycle:03d}"
    report_path = f"loops/{loop_id}/artifacts/{cycle_id}-completion-report.json"
    schema_path = "scripts/loop_completion_report.schema.json"
    runner_path_display = (
        str(runner_path.relative_to(repo_root))
        if runner_path is not None
        else "(shared wrapper defaults; add loops/<loop-id>/runner.json to override)"
    )
    state_status = state.get("status", "unknown")
    owner = runner_config.get("owner", "codex")

    packet = f"""# Loop Cycle Packet

Loop: `{loop_id}`
Cycle: `{cycle_id}`
Owner: `{owner}`
Loop state: `{state_status}`
Auto-commit: disabled by default

## Objective
Advance exactly one bounded loop cycle without editing the repo control plane directly.

## Codex CLI Output Contract
- JSON Schema: `{schema_path}`
- Completion report path: `{report_path}`
- The wrapper stages raw Codex output in a temporary file and only promotes it to `{report_path}` after the JSON parses successfully
- Return one JSON object that satisfies the schema exactly.
- The wrapper will ingest that JSON into `results.jsonl` and state updates. Do not append to loop control-plane files yourself.

## Required Read Order
1. `loops/_handoff.md`
2. `loops/{loop_id}/state.json`
3. `loops/{loop_id}/ledger.md`
4. recent `loops/{loop_id}/results.jsonl`
5. `loops/{loop_id}/charter.md`
6. `{runner_path_display}`

## Evaluator Contract
- Run `scripts/loop_eval.sh --loop {loop_id}`
- Loop-local evaluator config source: `{runner_path_display}`
- Shared wrapper defaults are used automatically if a loop-local `runner.json` is absent.

## Loop-Local Runner Config
```json
{json.dumps(runner_config, indent=2)}
```

## Global Handoff
```md
{handoff}
```

## Charter
```md
{charter}
```

## Ledger
```md
{ledger}
```

## State
```json
{json.dumps(state, indent=2)}
```

## Recent Results
```json
{json.dumps(recent_results, indent=2)}
```

## Completion Report Fields
- `recommendation`: one of `keep`, `revert`, `blocked`, or `emit-spec`
- `summary`: short best-result summary for `state.json`
- `hypothesis`: bounded cycle hypothesis
- `action_summary`: what changed or what decision was made
- `mutable_surfaces`: repo-relative surfaces touched or intentionally considered mutable
- `resource_locks`: any locks needed or held; use `[]` when none
- `baseline`: `{{"value": ..., "unit": "...", "source": "..."}}`
- `candidate`: `{{"value": ..., "unit": "..."}}`
- `metrics`: array of `{{"key": "...", "value": ...}}` entries; the wrapper will normalize it back to the repo's flat metric map
- `artifacts`: array of `{{"key": "...", "path": "..."}}` entries; the wrapper will normalize it back to the repo's artifact map
- `emitted_spec`: spec id string or `null`
- `notes`: concise evidence notes
- Required `state_updates`: return `null` when there are no wrapper-owned updates
- If `state_updates` is an object, include `status`, `next_action`, and `latest_baseline`
- Use `null` for unchanged `state_updates` fields
- If `latest_baseline` is present, include `status`, `artifact`, and `cycle_id`; use `null` for `cycle_id` if the wrapper should fill the current cycle id automatically

## Lease Rules
- Advance one bounded cycle only.
- Use `scripts/loop_eval.sh --loop {loop_id}` for repo validation.
- Do not update `loops/_handoff.md`, `specs/_handoff.md`, any `state.json`, or any `results.jsonl` directly.
- Keep `loops/` and `specs/` as the only control plane. Do not create side ledgers.
- If the loop is paused or blocked, preserve that state unless the human explicitly resumed it and the wrapper invocation allows it.
"""
    return packet


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo-root", default=".")
    parser.add_argument("--loop", required=True)
    parser.add_argument("--results-tail", type=int)
    parser.add_argument("--output")
    args = parser.parse_args()

    repo_root = Path(args.repo_root).resolve()
    packet = make_packet(repo_root, args.loop, args.results_tail)

    if args.output:
        Path(args.output).write_text(packet, encoding="utf-8")
    else:
        print(packet)


if __name__ == "__main__":
    main()
