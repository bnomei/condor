# Design: 006-continuous-stress-pack-v0

## Objective

Land the first Condor-owned continuous stress corpus so Wave A/B can discriminate polygonal solvers. Fixture design is the product (`G-CONT-STRESS`).

## Scope

In scope:
- `fixtures/polygon_scene_stress_pack_v0.toml`
- `load_polygon_scene_stress_pack` (and internal parse path) on the polygon substrate
- four families: `macro-boulder-open`, `u-trap-arena`, `pillar-forest`, `repeated-query-static`
- focused load/family tests
- short docs + README pointer

Out of scope:
- Criterion benches, portfolio reports, scorecard/tracker promotion (`007`)
- TFS diagnostics or engineering keep/revert (`008`)
- third-party map redistribution
- navmesh stress families

## Reuse Targets

- `PolygonScenePack` / `PolygonSceneFixture` / oracle shapes in `src/polygonal.rs`
- `fixtures/polygon_scene_pack_v0.toml` and `load_polygon_scene_pack` as the parse/load precedent
- existing continuous pathfinder contracts for optional smoke checks only

## Validation Plan

- `cargo test --test polygon_scene_stress_pack_v0` (or equivalent focused pack test)
- stress pack loads with all four required families present
- oracle/witness validation on exact-cost scenes
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
