# Interpolated Replanning Capture Catalog v0

`condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog` is
the canonical catalog for the landed interpolated replanning capture/report
matrix.

It covers the current fixed-goal, moving-goal, partial-path, and fallback
surfaces at both the foundation and direct `FieldDStar` stages.

## Rust surface

Use:

- `condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog()`

Each row exposes:

- `family`
- `stage`
- `capture_target`
- `pack_id`
- `artifact_path`
- `rationale`

## Canonical export

```sh
cargo run -p condor-bench --example capture_interpolated_replanning_capture_catalog
```

Default output path:

```text
artifacts/replanning/interpolated-replanning-capture-catalog-v0.json
```

Optional override:

```sh
cargo run -p condor-bench --example capture_interpolated_replanning_capture_catalog -- /tmp/replanning-catalog.json
```

## Relation to `capture_replan_report`

`examples/capture_replan_report.rs` remains the executor for the current trace
packs and benchmark-report artifacts.

This catalog does not change any capture behavior. It only centralizes the
landed target names and canonical artifact paths so docs, tooling, and users do
not need to reconstruct the matrix by hand.
