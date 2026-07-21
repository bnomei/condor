# Benchmark Progress Tracker v0

`condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker` is a static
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
- deterministic JSON export ordering by `row_id`
- `domain` and optional `family` grouping
- evidence kind labels such as `artifact`, `capture`, `atlas-provenance`, and
  `gap`
- a structured `evidence` object with optional documentation, artifact,
  capture-target, and community-atlas provenance pointers
- optional standing-summary and gap pointers
- optional community-atlas family and provenance fields

Community-derived rows reference the atlas provenance for Condor-owned local
fixtures informed by Moving AI and Iron Harvest. These rows do not claim
official upstream benchmark parity.

## Canonical export and schema

```sh
cargo run -p condor-bench --example capture_benchmark_progress_tracker
```

Default output path:

```text
artifacts/catalogs/benchmark-progress-tracker-v0.json
```

The generated JSON is a versioned object with this stable top-level shape:

```text
{
  "schema_version": "benchmark-progress-tracker-v0",
  "generated_by": "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::export",
  "rows": [
    {
      "row_id": "...",
      "domain": "...",
      "family": "... or null",
      "tracked_surface": "...",
      "status": "covered | capture-only | gap",
      "evidence_kind": "artifact | capture | atlas-provenance | gap",
      "evidence": {
        "artifact_path": "... or null",
        "doc_path": "... or null",
        "capture_target": "... or null",
        "atlas_family_id": "... or null",
        "atlas_source_name": "... or null",
        "atlas_provenance": "... or null"
      },
      "standing_summary": "... or null",
      "gap_note": "... or null",
      "rationale": "..."
    }
  ]
}
```

The companion schema is checked in at:

```text
artifacts/catalogs/benchmark-progress-tracker-v0.schema.json
```

Optional override:

```sh
cargo run -p condor-bench --example capture_benchmark_progress_tracker -- /tmp/benchmark-progress-tracker.json
```

The crate excludes `artifacts/**` from package publishing through
`Cargo.toml`, so the checked-in catalog and schema are repository/release
evidence for docs, local tooling, and release review. They are not crate package
contents. Consumers that install the crate should use the Rust API and
regenerate the JSON when they need the machine-readable catalog.

## Public readiness discovery

Tools can discover the tracker through the same static readiness surfaces used
for the rest of Condor's public catalogs:

- `ConsumerSurfaceIndex::catalog()` includes `benchmark-progress-tracker-v0`
  with the `cargo run -p condor-bench --example capture_benchmark_progress_tracker` command and
  `artifacts/catalogs/benchmark-progress-tracker-v0.json` artifact path.
- `StabilityMatrix::rows()` marks the tracker as a supporting surface and
  points at the same export command and artifact path.

No hosted service is required. Consumers can link against
`BenchmarkProgressTracker::rows()` for structured data, or run the capture
example during their own release or documentation workflow to regenerate JSON.
