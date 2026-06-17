# Design -- interpolated-replanning-capture-catalog-v0

## Summary

The replanning lane now has a complete interpolated capture/report matrix:

- fixed-goal foundation
- fixed-goal `FieldDStar`
- moving-goal foundation
- moving-goal `FieldDStar`
- partial-path foundation
- partial-path `FieldDStar`
- fallback foundation
- fallback `FieldDStar`

Those surfaces already exist, but the names and canonical artifacts are still
spread across `capture_replan_report`, benchmark docs, and roadmap notes. This
packet adds one stable catalog surface and one canonical JSON export without
changing replanning semantics.

## Reuse-first plan

- Reuse the current capture target names from `examples/capture_replan_report.rs`.
- Reuse the current canonical artifact paths already tracked in
  `artifacts/benchmark-reports/`.
- Reuse the current lane framing from `docs/benchmark-harness-v0.md` and
  `docs/grand-plan-v1.md`.

## Implementation shape

1. Add a small `src/replanning_capture_catalog.rs` module that defines:
   - family enum
   - stage enum
   - capture-surface row struct
   - one static catalog with the current eight rows
2. Export the new catalog types from `src/lib.rs`.
3. Add `examples/capture_interpolated_replanning_capture_catalog.rs` that
   serializes the catalog to a canonical JSON artifact and supports an optional
   output-path override.
4. Add one test file that:
   - proves the catalog has exactly eight rows with the expected family/stage
     coverage
   - runs the export example and parses the JSON
5. Add one short user-facing doc and a README pointer.

## Verification plan

- `cargo test --test interpolated_replanning_capture_catalog_v0`
- `cargo run --example capture_interpolated_replanning_capture_catalog`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
