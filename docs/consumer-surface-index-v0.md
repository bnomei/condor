# Consumer Surface Index v0

`condor_bench::consumer_surface_index::ConsumerSurfaceIndex` is the canonical
discovery surface for Condor's current user-facing ecosystem packet set.

It indexes the landed solver-portfolio, replanning catalog, and benchmark
progress tracker packets so users and tooling can find the right doc, Rust
entrypoint, example command, or machine-readable artifact without
reconstructing that map by hand.

## Rust surface

Use:

- `condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog()`

Each row exposes:

- `packet_id`
- `domain`
- `kind`
- `doc_path`
- `rust_entrypoint`
- `example_command`
- `artifact_path`
- `rationale`

## Canonical export

```sh
cargo run -p condor-bench --example capture_consumer_surface_index
```

Default output path:

```text
artifacts/catalogs/consumer-surface-index-v0.json
```

Optional override:

```sh
cargo run -p condor-bench --example capture_consumer_surface_index -- /tmp/consumer-surface-index.json
```

## Current packet coverage

- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`
- `interpolated-replanning-capture-catalog-v0`
- `benchmark-progress-tracker-v0`

Lane migration and candidate lifecycle documentation is tracked under
[`docs/lanes/README.md`](docs/lanes/README.md) with shared governance in
[`docs/promotion/README.md`](docs/promotion/README.md).
