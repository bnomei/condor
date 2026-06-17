# Design: 004-dynamic-navmesh-update-foundation

## Objective

Add a bounded dynamic navmesh foundation over current cells and portals. The task chain proves update semantics, prepared invalidation, deterministic traces, a rebuild-backed dynamic prepared query helper, and capture/reporting without tactical behavior or mesh generation.

## Scope

In scope:
- cell/portal availability updates
- materialized static navmesh snapshots
- rebuild-only prepared invalidation
- rebuild-backed prepared requery helper
- update-plus-requery fixtures
- capture/report example
- optional scorecard/readiness evidence
- docs

Out of scope:
- arbitrary geometry edits
- mesh carving or triangulation
- tactical scoring, threat fields, steering
- in-place prepared repair

## Current-State Facts

- `src/navmesh/mod.rs:119` defines static `Navmesh` cells and portals.
- `src/navmesh/mod.rs:224` runs current raw query semantics.
- `src/navmesh/mod.rs:402` defines raw query outcomes.
- `src/navmesh/prepared.rs:127` through `src/navmesh/prepared.rs:153` builds prepared caches from a static snapshot.
- `tests/navmesh_foundation_v0.rs:16` and `tests/prepared_navmesh_foundation_v0.rs:18` cover raw and prepared current behavior.

## Architecture

Add dynamic update types near the navmesh model. A dynamic state owns a base `Navmesh`, tracks disabled cell ids and portal pairs, and materializes the current static `Navmesh` for query. Prepared maps are not mutated in place; any update invalidates them, and callers rebuild from the materialized navmesh before prepared requery.

Suggested types:
- `DynamicNavmeshUpdate`
- `DynamicNavmeshState`
- `DynamicNavmeshUpdateTrace`
- `DynamicNavmeshUpdateTracePack`
- `DynamicNavmeshUpdateReport`
- `DynamicPreparedNavmeshQuery` or equivalent rebuild-backed helper

The helper should wrap the apply/materialize/rebuild/requery sequence and return raw/prepared outcomes from the same materialized state. It remains rebuild-only and must not mutate prepared data in place.

## Traceability

| Requirement | Task(s) | Validation | Risk/Open Decision |
| --- | --- | --- | --- |
| R001 | T001 | `cargo test --test dynamic_navmesh_update_foundation_v0` | None |
| R002 | T001 | `cargo test --test dynamic_navmesh_update_foundation_v0` | None |
| R003 | T001 | `cargo test --test dynamic_navmesh_update_foundation_v0` | None |
| R004 | T001, T003 | `cargo run --example capture_dynamic_navmesh_report` | None |
| R005 | T001, T003 | docs review | None |
| R006 | T002 | `cargo test --test dynamic_navmesh_rebuild_query_v0` | None |
| R007 | T003 | `cargo test --test benchmark_scorecard_v0`; `cargo test --test stability_matrix_v0` | None |
| R008 | T001, T002, T003 | code review against scope | Tactical/incremental work deferred |

## Validation Plan

- `cargo test --test dynamic_navmesh_update_foundation_v0`
- `cargo test --test dynamic_navmesh_rebuild_query_v0`
- `cargo run --example capture_dynamic_navmesh_report`
- `cargo test --test benchmark_scorecard_v0`
- `cargo test --test stability_matrix_v0`
- `cargo test --test navmesh_foundation_v0 --test prepared_navmesh_foundation_v0 --test navmesh_exact_search_contract_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
