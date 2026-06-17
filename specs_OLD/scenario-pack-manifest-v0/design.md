# Design -- scenario-pack-manifest-v0

## Summary

Add a repo-tracked manifest for the initial benchmark scenario pack and update
the Criterion baseline bench to load scenarios from that manifest instead of
hardcoding a single case inline.

This spec stays inside the benchmark surface:

- `Cargo.toml`
- `benches/`
- `fixtures/`

It does not change the library API or algorithm semantics.

## Discovery Findings

- The current benchmark harness is one hardcoded case in `benches/baseline.rs`.
- `docs/map-corpus-v0.md` already defines the starter families the project
  wants for `v0`.
- `docs/benchmark-harness-v0.md` already defines the required benchmark slices,
  mandatory metrics, and scenario-pack admission rules.
- There is no `fixtures/` directory yet, so this spec can define the initial
  benchmark fixture structure cleanly.
- The benchmark surface can own deterministic scenario construction logic
  without changing the library, as long as it uses the public API for the
  actual searches.

## Proposed Shape

- Add `fixtures/benchmark_scenario_pack_v0.toml` as the authoritative manifest.
- Add one benchmark support module under `benches/` to:
  - deserialize the manifest
  - build deterministic `Grid` scenarios from manifest entries
  - expose scenario metadata plus `SearchRequest`
- Update `benches/baseline.rs` to iterate over all manifest scenarios and
  benchmark BFS under scenario-id keyed benchmark names.

## Manifest Model

The manifest should contain:

- pack metadata:
  - `pack_id`
  - `format_version`
- scenario entries with:
  - `scenario_id`
  - `family`
  - `slice`
  - `generator`
  - `width`
  - `height`
  - `start`
  - `goal`
  - `movement_model`
  - `cost_model`
  - `benchmark_reason`
  - generator-specific deterministic parameters

## Scenario Coverage

The first manifest should contain at least:

- one density-driven synthetic scenario
- one structural synthetic scenario
- one structured human-like scenario
- one chokepoint scenario
- one adversarial scenario

The existing `bfs/128x128-gap-wall` case should be preserved as the chokepoint
entry so the current bootstrap measurement remains represented.

## Verification Plan

- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
