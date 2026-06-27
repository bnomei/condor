DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/benchmark_capture.rs:211-217 | Slug: criterion-prefix-mismatch

# Criterion estimate resolution can bind wrong benchmark via directory prefix

## Finding

When the exact Criterion estimates path is missing, `resolve_estimates_path` falls back to any directory whose name is a prefix of the expected benchmark directory name (`expected_name.starts_with(directory_name)`). A single-ID resolve can succeed with estimates from a different benchmark that shares a prefix.

## Violated Invariant Or Contract

Resolved `estimates_path` must correspond to the requested `benchmark_id`, not merely share a truncated directory prefix. Timing evidence attached to a capture report must belong to that benchmark's Criterion run.

## Oracle

`reject_duplicate_estimate_paths` test covers multi-ID batches but not single-ID prefix collisions. Exact path resolution uses `criterion_directory_name(benchmark_id)` with `/` → `_` substitution.

## Counterexample

Request `benchmark_id = "bfs/corpus-a"` (`expected_name = "bfs_corpus-a"`). Criterion root contains only `bfs/new/estimates.json` from an older `bfs/` group run. Prefix `"bfs_corpus-a".starts_with("bfs")` matches; function returns BFS group's estimates for corpus-a capture.

## Why It Might Matter

Benchmark capture reports can record wrong `timing_ns` values, corrupting scorecards and release-readiness evidence without surfacing an error.

## Proof

**Counterexample value:** `benchmark_id = "bfs/corpus-a"` with sole directory `bfs/` present.

**Control-flow trace:** exact path missing → scan directories → prefix match → return first `estimates.json` found.

## Counterevidence Checked

`reject_duplicate_estimate_paths` blocks two requested IDs sharing one truncated directory in the same batch. `capture_benchmark_report` resolves full packs together, triggering duplicate detection. Public `resolve_estimate_coverage` API still allows single-ID prefix collision.

## Suggested Next Step

Require exact directory name match for fallback, or require `directory_name == expected_name` truncated to Criterion's max length with explicit truncation metadata.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `resolve_estimates_path` accepted any directory whose name was a prefix of `expected_name` (`expected_name.starts_with(directory_name)`), so a short group dir like `bfs` matched `bfs_corpus-a`.
- 2026-06-27: corrected the fix. The first attempt gated the prefix fallback on Criterion's `MAX_DIRECTORY_NAME_LEN = 64`, but this repo flattens ids to a single directory with `/`->`_` (not Criterion's nested per-component dirs), and `tests/benchmark_capture_reliability_v0.rs::complete_capture_coverage_resolves_expected_paths` legitimately truncates `bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128` (flattened len 51, ≤64) to `bfs_corpus` — the length gate wrongly rejected it. Replaced with a structural rule (`is_truncated_prefix_directory`): a fallback directory must be a strict prefix that ends at a component boundary (next char is `_`) AND span ≥2 components (contains `_`). This rejects the single-component sibling-group dir `bfs` while resolving genuine multi-component truncations (`bfs_corpus`, `rectangular-symmetry-reduction_corpus`). Regression test `rejects_short_group_prefix_directory_for_single_benchmark` and both truncation tests pass, and the reliability integration test passes.
- 2026-06-27: reopened after verification. The single-component `bfs` collision is blocked, but the current fallback still accepts any multi-component strict boundary prefix without verifying that the directory belongs to the requested benchmark. A single-ID resolve for `bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128` accepts `bfs_corpus/new/estimates.json` via `is_truncated_prefix_directory`, and `load_estimates` reads only timing estimates with no benchmark identity check. That path can still attach a shorter prefix benchmark's timing evidence to a longer requested benchmark.
- 2026-06-27: fixed. Truncated-prefix fallback now validates the sibling `new/benchmark.json` Criterion identity before accepting a candidate estimates path. A structural prefix like `bfs_corpus` is accepted only when its `full_id` equals the requested benchmark id, so stale shorter prefix artifacts are ignored instead of attached to longer benchmark reports. Added regression test `rejects_stale_multi_component_prefix_directory_for_single_benchmark`; `cargo test benchmark_capture` passes.

DEVANA-KEY: src/benchmark_capture.rs:211-217 | P2 | criterion-prefix-mismatch
DEVANA-SUMMARY: Status=fixed | P2 high src/benchmark_capture.rs:211-217 - Single-benchmark Criterion estimate fallback matches directory name prefixes, attaching wrong timing evidence to capture reports.
