# Design

## Summary

Move Criterion artifact discovery and coverage validation into a shared helper
that can be used by benchmark report capture. Successful report generation keeps
the current schema unchanged. Missing coverage becomes a first-class failure
with explicit benchmark ids and rerun guidance.

## Proposed shape

- Introduce a small shared helper for:
  - translating `algorithm + scenario pack` into expected benchmark ids
  - locating the Criterion estimate artifacts for those ids
  - returning a structured coverage result instead of partial implicit success
- Make `examples/capture_benchmark_report.rs` depend on that helper before it
  writes a report file.
- Preserve the current JSON report payload on success.
- Return a deterministic error on missing coverage that includes:
  - the missing benchmark ids
  - the missing artifact paths when available
  - a narrow rerun hint

## Boundaries

- Do not change the benchmark scenario pack format.
- Do not change the canonical benchmark report schema.
- Do not redesign Criterion benchmarking itself in this packet.
- Do not reopen JPS or RSR algorithm logic here.

## Verification

- Automated verification should exercise:
  - complete coverage for a small deterministic fixture tree
  - partial coverage that must fail with an explicit missing benchmark list
- Repo validation remains:
  - `cargo fmt --all`
  - `cargo test`
  - `cargo check --benches`
  - `cargo clippy --all-targets --all-features -- -D warnings`
