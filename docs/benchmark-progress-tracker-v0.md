# Benchmark Progress Tracker v0

`condor::benchmark_progress_tracker::BenchmarkProgressTracker` is a static
export-first catalog over Condor's current benchmark progress. It groups the
scorecard surfaces by domain and family, keeps stable row ids, labels each row
as `covered`, `capture-only`, or `gap`, and points to the evidence behind that
status.

The tracker is not a benchmark runner, hosted service, online submission
system, or leaderboard. It does not download third-party corpora and it does
not parse Markdown comparison tables as source truth.

## Tracker versus scorecard

The benchmark scorecard answers the narrow coverage question: which curated
surface has a benchmark artifact, capture-only proof, or explicit gap?

The progress tracker keeps those same public status labels but adds:

- deterministic row ids for machine consumers
- `domain` and optional `family` grouping
- evidence kind labels such as `artifact`, `capture`, `atlas-provenance`, and
  `gap`
- optional documentation, artifact, capture-target, standing-summary, and gap
  pointers
- optional community-atlas family and provenance fields

Community-derived rows reference the atlas provenance for Condor-owned local
fixtures informed by Moving AI and Iron Harvest. These rows do not claim
official upstream benchmark parity.

## Canonical export

```sh
cargo run --example capture_benchmark_progress_tracker
```

Default output path:

```text
artifacts/catalogs/benchmark-progress-tracker-v0.json
```

Optional override:

```sh
cargo run --example capture_benchmark_progress_tracker -- /tmp/benchmark-progress-tracker.json
```

The crate excludes `artifacts/**` from package publishing, so the checked-in
catalog is a repository artifact for docs, local tooling, and release review.
Consumers that install the crate should use the Rust API and regenerate the
JSON when they need the machine-readable catalog.

## Public readiness discovery

Tools can discover the tracker through the same static readiness surfaces used
for the rest of Condor's public catalogs:

- `ConsumerSurfaceIndex::catalog()` includes `benchmark-progress-tracker-v0`
  with the `cargo run --example capture_benchmark_progress_tracker` command and
  `artifacts/catalogs/benchmark-progress-tracker-v0.json` artifact path.
- `StabilityMatrix::rows()` marks the tracker as a supporting surface and
  points at the same export command and artifact path.

No hosted service is required. Consumers can link against
`BenchmarkProgressTracker::rows()` for structured data, or run the capture
example during their own release or documentation workflow to regenerate JSON.
