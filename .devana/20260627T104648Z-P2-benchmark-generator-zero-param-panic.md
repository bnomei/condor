DEVANA-FINDING: v1
DEVANA-STATE: fixed | P2 | medium | security=no
DEVANA-KEY: src/benchmark_scenario_pack.rs:310 | benchmark-generator-zero-param-panic

# Benchmark scenario generators panic on zero-valued manifest parameters

## Finding

`build_scenario` dispatches to procedural grid generators whose spacing/modulus
parameters come straight from the parsed manifest via `expect_param`, which only
checks that the value is *present* (`Some`), never that it is non-zero. Several
generators then feed that value into an operation that is undefined for zero,
producing an arithmetic panic instead of the descriptive `Err` the loader uses
for every other malformed field:

- `build_density_scatter` — `... % modulus` where `modulus = u64::from(block_modulus)` (src/benchmark_scenario_pack.rs:310). `block_modulus = 0` → "attempt to calculate the remainder with a divisor of zero".
- `build_rooms_and_corridors` — `(spacing..).step_by(spacing)` (src/benchmark_scenario_pack.rs:328). `partition_spacing = 0` → `Iterator::step_by` panics ("step must be non-zero").
- `build_warehouse_aisles` — `(aisle_spacing..).step_by(aisle_spacing)` (src/benchmark_scenario_pack.rs:355) and `y % cross_aisle_spacing` (src/benchmark_scenario_pack.rs:357). `aisle_spacing = 0` → `step_by` panic; `cross_aisle_spacing = 0` → divide-by-zero panic.
- `build_comb_teeth` — `(2..).step_by(tooth_spacing)` (src/benchmark_scenario_pack.rs:383). `tooth_spacing = 0` → `step_by` panic.

All of these panic in **every** build profile (they are explicit runtime checks,
not debug-only overflow checks).

## Violated Invariant Or Contract

Malformed manifest input on the scenario-pack loader must return `Result::Err`,
never panic. The loader already honors this for many fields: unsupported
`cost_model` (line 183), empty `benchmark_reason` (line 192), grid/request
dimension mismatch (lines 221, 233), and out-of-grid cost rectangles (line 412)
all return descriptive `Err` values naming the scenario. The `expect_param`
helper exists specifically to turn missing parameters into named errors. A
zero-valued spacing/modulus skips all of that and aborts the process with a
cryptic arithmetic-panic message.

## Oracle

- Neighboring code in the same function returns structured `Err` for other
  malformed manifest values (lines 183, 192, 221, 233, 412).
- The already-filed, still-open sibling finding `benchmark-scenario-zero-panic`
  (src/benchmark_scenario_pack.rs:202) establishes the repo-accepted contract
  that a malformed manifest value must yield `Err`, not panic. That report
  covers only `Grid::new` zero dimensions at line 202; fixing it leaves every
  generator-parameter panic above intact.

## Counterexample

`load_scenario_pack_from_str` with a TOML manifest containing one scenario whose
`generator = "density-scatter"` and `block_modulus = 0`:

```toml
pack_id = "x"
format_version = 1
[[scenarios]]
scenario_id = "s"
family = "f"
slice = "sl"
generator = "density-scatter"
width = 4
height = 4
start = [0, 0]
goal = [3, 3]
movement_model = "4-way"
cost_model = "uniform"
benchmark_reason = "r"
seed = 1
block_modulus = 0
block_threshold = 1
```

`toml::from_str` succeeds → `build_scenario` → `build_density_scatter` → first
interior cell evaluates `noise % 0` (line 310) → panic. Equivalent one-line
manifests with `partition_spacing = 0` (rooms-and-corridors),
`aisle_spacing = 0` or `cross_aisle_spacing = 0` (warehouse-aisles), or
`tooth_spacing = 0` (comb-teeth) panic at lines 328 / 355 / 357 / 383.

## Why It Might Matter

A single zero-valued generator parameter in a manifest crashes the whole process
instead of returning a load error that names the offending scenario. This is the
same defect family the maintainers already accepted as actionable for line 202,
but at additional, distinct code sites that the line-202 fix does not touch.

## Proof

- Control-flow trace: `load_scenario_pack_from_str` → `build_scenario`
  (line 207/208/209/211) → generator → arithmetic op on an unvalidated
  manifest value (lines 310 / 328 / 355 / 357 / 383) → panic.
- Counterexample value: `block_modulus = 0` (or any of the spacing params = 0).
- Cross-entry / contract mismatch: every other malformed-field branch in the
  same function returns `Err`; these branches panic.

## Counterevidence Checked

- `expect_param` (line 451) validates presence only (`Option` → value), not
  range, so zero passes through unguarded.
- The shipped embedded manifests (`MANIFEST`, `WEIGHTED_MANIFEST`, etc.) use
  non-zero spacing/modulus, so the default `ScenarioPackKind::load` path does not
  trigger it today.
- Strongest false-positive reason: `load_scenario_pack_from_str` is private and
  the public `ScenarioPackKind::load` surface currently only loads embedded,
  trusted manifests, so the untrusted-input path is narrow. Rejected as a reason
  to omit because (a) the repo already accepted exactly this reachability
  argument for the sibling line-202 finding, and (b) even a maintainer authoring
  a new scenario hits a cryptic panic instead of the descriptive `expect_param`
  error the loader is built to produce. Confidence is set to medium to reflect
  the narrow current input boundary.

## Suggested Next Step

Extend `expect_param` (or add a small `expect_nonzero_param`) so spacing/modulus
parameters that must be `>= 1` return a named `Err` for zero, and cover
`block_modulus`, `partition_spacing`, `aisle_spacing`, `cross_aisle_spacing`, and
`tooth_spacing`. Add a regression test asserting `block_modulus = 0` returns
`Err`.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2
`DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence
prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`.
Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below
with evidence checked.

## Status Notes

- 2026-06-27: open by Devana. Static source inspection confirmed divide-by-zero
  at line 310/357 and `step_by(0)` panics at lines 328/355/383, reachable via
  `load_scenario_pack_from_str`. Distinct from line-202 `benchmark-scenario-zero-panic`.
- 2026-06-27: confirmed and fixed. Verified all five sites: `noise % modulus` (block_modulus), `(spacing..).step_by(spacing)` (partition_spacing), `(aisle_spacing..).step_by(aisle_spacing)` + `y % cross_aisle_spacing` (warehouse-aisles), `(2..).step_by(tooth_spacing)` (comb-teeth) — each panics on a zero manifest value because `expect_param` only checks presence. Added an `expect_nonzero_param<T: Copy + PartialEq + From<u8>>` helper that returns a named "must be greater than zero" error, and routed `block_modulus`, `partition_spacing`, `aisle_spacing`, `cross_aisle_spacing`, and `tooth_spacing` through it (kept `block_threshold`, `gap_width`, `gap_x`, `gap_y` on plain `expect_param` — zero is harmless for those). Added regression test `zero_valued_generator_parameters_return_error_instead_of_panicking` covering all five params (both the `%` and `step_by` panic shapes). Real weighted/community packs still load; clippy clean. Pairs with the line-202 fix committed alongside.

DEVANA-KEY: src/benchmark_scenario_pack.rs:310 | benchmark-generator-zero-param-panic
DEVANA-SUMMARY: fixed | P2 | medium | Zero-valued generator parameters (block_modulus, partition/aisle/cross-aisle/tooth spacing) in a scenario manifest cause divide-by-zero and step_by(0) panics instead of a descriptive load error.
