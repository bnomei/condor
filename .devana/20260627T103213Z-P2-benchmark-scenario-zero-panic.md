DEVANA-FINDING: v1
DEVANA-STATE: fixed | P2 | high | security=no
DEVANA-KEY: src/benchmark_scenario_pack.rs:202 | benchmark-scenario-zero-panic

# Benchmark scenario pack panics on zero grid dimensions in manifest strings

## Finding

`build_scenario` in `benchmark_scenario_pack.rs` calls `Grid::new(spec.width, spec.height).expect("grid dimensions are valid")`. When a manifest declares `width = 0` or `height = 0`, `Grid::new` returns `Err`, but the loader panics instead of propagating the error. Public loaders `load_scenario_pack_from_str`, `load_weighted_scenario_pack`, and related entry points accept arbitrary TOML strings.

## Violated Invariant Or Contract

Malformed manifest input on public loader surfaces must return `Result::Err`, never panic. Sibling loaders (`mapf.rs`, `any_angle.rs`, `navmesh/mod.rs`) propagate `Grid::new` with `?`.

## Oracle

`Grid::new` returns `GridBuildError` for zero dimensions (`grid/mod.rs`). MAPF and any-angle loaders error on invalid grid construction.

## Counterexample

TOML scenario manifest with `width = 0`, `height = 5`, valid `format_version` and `pack_id` → `toml::from_str` succeeds → `build_scenario` → `Grid::new` returns `Err` → `.expect` panics.

## Why It Might Matter

Any code path accepting user-supplied or generated benchmark manifests can crash the process on a single invalid dimension field instead of returning a structured load error.

## Proof

**Control-flow trace:** `load_scenario_pack_from_str` → `build_scenario` → `Grid::new` Err branch → `.expect` panic (line 202).

## Counterevidence Checked

- Shipped `fixtures/benchmark_scenario_pack_v0.toml` uses valid dimensions.
- Strongest false-positive reason: only embedded trusted manifests are loaded — rejected because `load_*_from_str` helpers are reachable from public `ScenarioPackKind::load` APIs.

## Suggested Next Step

Replace `.expect` with `?` and map `GridBuildError` into the pack load error type. Add a test that `width = 0` returns `Err`.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: confirmed and fixed. `build_scenario` panicked via `Grid::new(...).expect("grid dimensions are valid")` on a zero `width`/`height` while the function returns `Result`. Replaced the `.expect` with `map_err(...)? ` producing a structured error (`scenario '<id>' has invalid grid dimensions WxH: <GridBuildError>`), matching the `?`-propagating convention in the MAPF/any-angle/navmesh loaders. Note: the report's "public reachability" framing is slightly overstated — `load_scenario_pack_from_str` is private and the public `ScenarioPackKind::load` paths only feed trusted embedded manifests — but the `.expect` was still a latent panic on a fallible op inside a `Result` function, so the defensive fix stands. Added unit test `zero_grid_dimensions_return_error_instead_of_panicking` (drives the private loader with a `width = 0` manifest, asserts a structured error rather than a panic). The weighted/atlas benchmark-pack integration tests still load real fixtures; clippy clean.

DEVANA-KEY: src/benchmark_scenario_pack.rs:202 | benchmark-scenario-zero-panic
DEVANA-SUMMARY: fixed | P2 | high | build_scenario panics when Grid::new rejects zero dimensions in user-supplied benchmark manifest strings.