# Design -- benchmark-progress-tracker-v0

## Summary

Add one public-facing benchmark progress tracker that summarizes Condor's
benchmark surfaces and open gaps more directly than raw artifacts alone.

## Why this packet now

- Condor already has many benchmark and report artifacts, but the public story
  still requires manual inspection.
- The current benchmark scorecard is a good coverage snapshot, but not yet a
  progress tracker over families, domains, and surfaced standings.
- A static export-first tracker is the smallest honest step before any hosted
  experience.

## Reuse-first plan

- Reuse the benchmark scorecard artifact and coverage classes where possible.
- Reuse public-surface audit and consumer discovery patterns for row metadata.
- Reuse the community atlas and future MAPF/dynamic-navmesh surfaces once they
  are landed instead of inventing synthetic benchmark families.

## Implementation shape

1. Add one tracker catalog surface over benchmark families and public status
   classes.
2. Add one export example and one canonical artifact.
3. Add docs that explain how the tracker differs from the scorecard.
4. Add tests proving the expected tracked rows and statuses remain stable.

## Verification plan

- `cargo test --test benchmark_progress_tracker_v0`
- `cargo run --example capture_benchmark_progress_tracker`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
