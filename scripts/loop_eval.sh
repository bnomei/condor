#!/usr/bin/env sh
# Repo-local Codex loop evaluator wrapper with loop-local config support.

set -eu

usage() {
  cat <<'EOF'
usage: scripts/loop_eval.sh --loop <loop-id> [--repo-root <path>]
EOF
}

LOOP_ID=""
ROOT="$(CDPATH= cd "$(dirname "$0")/.." && pwd)"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --loop)
      [ "$#" -ge 2 ] || {
        usage
        exit 64
      }
      LOOP_ID="$2"
      shift 2
      ;;
    --repo-root)
      [ "$#" -ge 2 ] || {
        usage
        exit 64
      }
      ROOT="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      usage
      exit 64
      ;;
  esac
done

[ -n "$LOOP_ID" ] || {
  usage
  exit 64
}

cd "$ROOT"

CONFIG_FILE="$(mktemp "${TMPDIR:-/tmp}/condor-loop-eval.XXXXXX")"
GATES_FILE="$(mktemp "${TMPDIR:-/tmp}/condor-loop-gates.XXXXXX")"
GATE_OUTPUT_FILE="$(mktemp "${TMPDIR:-/tmp}/condor-loop-gate-output.XXXXXX")"
MEASURE_FILE="$(mktemp "${TMPDIR:-/tmp}/condor-loop-measure.XXXXXX")"
trap 'rm -f "$CONFIG_FILE" "$GATES_FILE" "$GATE_OUTPUT_FILE" "$MEASURE_FILE"' EXIT HUP INT TERM

python3 - "$ROOT" "$LOOP_ID" >"$CONFIG_FILE" <<'PY'
import json
import sys
from pathlib import Path

DEFAULT_RUNNER_CONFIG = {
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


def merge_dict(base, override):
    merged = dict(base)
    for key, value in override.items():
        current = merged.get(key)
        if isinstance(current, dict) and isinstance(value, dict):
            merged[key] = merge_dict(current, value)
        else:
            merged[key] = value
    return merged


root = Path(sys.argv[1]).resolve()
loop_id = sys.argv[2]
config = DEFAULT_RUNNER_CONFIG
runner_path = root / "loops" / loop_id / "runner.json"
if runner_path.exists():
    config = merge_dict(config, json.loads(runner_path.read_text(encoding="utf-8")))
    config["_runner_path"] = str(runner_path.relative_to(root))
else:
    config["_runner_path"] = ""

json.dump(config, sys.stdout, indent=2)
PY

RUNNER_PATH="$(
  python3 - "$CONFIG_FILE" <<'PY'
import json
import sys

config = json.load(open(sys.argv[1], encoding="utf-8"))
print(config.get("_runner_path", ""))
PY
)"

MEASURE_COMMAND="$(
  python3 - "$CONFIG_FILE" <<'PY'
import json
import sys

config = json.load(open(sys.argv[1], encoding="utf-8"))
print(config["evaluator"]["measure"]["command"])
PY
)"

echo "=== Loop Evaluator ==="
echo "loop=$LOOP_ID"
if [ -n "$RUNNER_PATH" ]; then
  echo "runner_config=$RUNNER_PATH"
else
  echo "runner_config=(shared defaults)"
fi

python3 - "$CONFIG_FILE" <<'PY' >"$GATES_FILE"
import json
import sys

config = json.load(open(sys.argv[1], encoding="utf-8"))
for gate in config["evaluator"]["fast_gates"]:
    print(gate)
PY

while IFS= read -r gate; do
  [ -n "$gate" ] || continue
  gate_name="$(printf '%s' "$gate" | tr ' /' '__')"
  echo ""
  echo "=== Gate: $gate ==="
  GATE_OUTPUT=""
  if GATE_OUTPUT="$(sh -lc "$gate" 2>&1)"; then
    :
  else
    status="$?"
    printf '%s\n' "$GATE_OUTPUT"
    echo "FATAL: gate failed: $gate"
    exit "$status"
  fi
  printf '%s\n' "$GATE_OUTPUT"
  printf '%s\n' "$GATE_OUTPUT" >"$GATE_OUTPUT_FILE"

  if printf '%s' "$gate" | grep -Eq '^cargo test([[:space:]]|$)'; then
    gate_tests_passed="$(
      python3 - "$GATE_OUTPUT_FILE" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
passed = sum(int(match.group(1)) for match in re.finditer(r"test result: ok\.\s+(\d+)\s+passed;", text))
print(passed)
PY
    )"
    if [ "$gate_tests_passed" -eq 0 ]; then
      echo "FATAL: cargo test gate ran zero tests: $gate"
      exit 1
    fi
    echo "METRIC gate_${gate_name}_tests_passed=$gate_tests_passed"
  fi
  echo "GATE name=$gate_name status=ok"
done <"$GATES_FILE"

echo ""
echo "=== Measure ==="

MEASURE_OUTPUT=""
if MEASURE_OUTPUT="$(sh -lc "$MEASURE_COMMAND" 2>&1)"; then
  :
else
  status="$?"
  printf '%s\n' "$MEASURE_OUTPUT"
  echo "FATAL: measurement command failed: $MEASURE_COMMAND"
  exit "$status"
fi

printf '%s\n' "$MEASURE_OUTPUT"
printf '%s\n' "$MEASURE_OUTPUT" >"$MEASURE_FILE"

python3 - "$CONFIG_FILE" "$MEASURE_FILE" <<'PY'
import json
import re
import sys

config = json.load(open(sys.argv[1], encoding="utf-8"))
measure_output_path = sys.argv[2]
measure = config["evaluator"]["measure"]
text = open(measure_output_path, encoding="utf-8").read()
non_empty_lines = [line for line in text.splitlines() if line.strip()]


def metric_value(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return "null"
    if isinstance(value, (int, float)):
        return str(value)
    return str(value).replace(" ", "_")


def to_ns(raw_value: str, unit: str) -> float:
    value = float(raw_value.replace(",", ""))
    factor = {
        "ns": 1.0,
        "us": 1_000.0,
        "µs": 1_000.0,
        "μs": 1_000.0,
        "ms": 1_000_000.0,
        "s": 1_000_000_000.0,
    }[unit]
    return value * factor


print("METRIC measure_succeeded=1")
print(f"METRIC measure_output_lines={len(non_empty_lines)}")
print(f"METRIC measure_output_bytes={len(text.encode('utf-8'))}")

profile = measure.get("profile")
if profile:
    print(f"METRIC measure_profile={metric_value(profile)}")

for key, value in sorted(measure.get("metadata", {}).items()):
    print(f"METRIC measure_{key}={metric_value(value)}")

criterion_match = re.search(
    r"\[\s*([0-9][0-9,._]*)\s+(ns|us|µs|μs|ms|s)\s+([0-9][0-9,._]*)\s+(ns|us|µs|μs|ms|s)\s+([0-9][0-9,._]*)\s+(ns|us|µs|μs|ms|s)\s*\]",
    text,
)
if criterion_match:
    lower, lower_unit, point, point_unit, upper, upper_unit = criterion_match.groups()
    print(f"METRIC criterion_lower_ns={to_ns(lower, lower_unit):.3f}")
    print(f"METRIC criterion_point_ns={to_ns(point, point_unit):.3f}")
    print(f"METRIC criterion_upper_ns={to_ns(upper, upper_unit):.3f}")
PY
