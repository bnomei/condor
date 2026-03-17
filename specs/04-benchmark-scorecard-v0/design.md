# Design -- benchmark-scorecard-v0

## Summary

Expose one bounded scorecard that tells external users which curated Condor
surfaces currently have benchmark/report coverage, which canonical artifacts
back that claim, and where explicit gaps remain.

## Why this packet now

- `quickstart-suite-v0` gives users the first-run path.
- The next public-readiness gap is transparency about current benchmark and
  report coverage.
- The repo already contains the necessary inputs in `README.md`,
  `docs/benchmark-harness-v0.md`, benchmark artifacts, and the productized
  discovery surfaces.

## Reuse-first plan

- Reuse current benchmark/report statements from `README.md`.
- Reuse canonical artifact paths already tracked in `artifacts/`.
- Reuse existing packet docs and public-surface audit rows instead of deriving
  coverage from algorithm internals.
- Keep the scorecard as a static reporting surface, not a new benchmark driver.

## Implementation shape

1. Add `src/benchmark_scorecard.rs` containing:
   - one scorecard row type
   - one coverage-status enum
   - one static scorecard over the curated public surface set
2. Export the scorecard surface from `src/lib.rs`.
3. Add `examples/capture_benchmark_scorecard.rs` that writes pretty JSON to
   `artifacts/catalogs/benchmark-scorecard-v0.json`.
4. Add `tests/benchmark_scorecard_v0.rs` that proves the expected row set,
   canonical artifact routing, and explicit gap handling remain stable.
5. Add `docs/benchmark-scorecard-v0.md` and a README pointer.

## Verification plan

- `cargo test --test benchmark_scorecard_v0`
- `cargo run --example capture_benchmark_scorecard`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
