# Release readiness v0

This checkpoint bundles the public-readiness chain (audit, curation, quickstart,
scorecard, and stability channels) into one manual release gate. The summary
artifact is `artifacts/catalogs/release-readiness-v0.json`, which mirrors the
table below.

| Gate | Status | Evidence |
| --- | --- | --- |
| Public surface audit | complete | `docs/public-surface-audit-v0.md` + `cargo run -p condor-bench --example capture_public_surface_audit` |
| Public API curation | complete | `docs/public-api-curation-v0.md` + `just test-condor-bench-product-surface` |
| Quickstart suite | complete | `docs/quickstart-suite-v0.md` + `cargo run --example quickstart_suite` |
| Benchmark scorecard | complete | `docs/benchmark-scorecard-v0.md` + `cargo run -p condor-bench --example capture_benchmark_scorecard` |
| Stability matrix | complete | `docs/stability-matrix-v0.md` + `cargo run -p condor-bench --example capture_stability_matrix` |
| Release readiness checklist | manual-checklist | this doc + `cargo run -p condor-bench --example capture_release_readiness` |

## Manual pre-release checklist

1. Re-run the evidence commands above after the final changelog or API edits, capturing the audit, scorecard, stability matrix, and release-readiness artifact again.
2. Confirm the curated README guidance still points at the public API map, solver portfolio guide, and the new release-readiness summary before tagging a release.
3. Review `artifacts/catalogs/release-readiness-v0.json` for any unexpected gate drift, and update the table above if a new manual gate is added.
4. Coordinate the release timing with any external stakeholders; do not claim a release is cut until the manual checklist above is signed off and the artifacts are uploaded to the release bundle.

This doc does not auto-publish the crate; it simply records the readiness table and the manual steps that must succeed before declaring the signal green.
