# Bench crate

## Mission

Own private benchmark lanes, capture/report writers, output resolution, and
deterministic product metadata in `condor-bench`.

## Scope

Benchmark packs, capture examples, logical evidence IDs, local output, and
catalog surfaces belong here; root consumer API and correctness corpora do not.

## Do

- Resolve generated output through `src/output.rs` below ignored `target/condor`.
- Keep benchmark-only packs here and preserve logical evidence IDs separately
  from resolved paths.

## Do not

- Do not add runtime algorithms, private candidates, consumer APIs, or tracked
  capture JSON/artifacts.
- Do not use plain `cargo bench` or make the root facade a normal dependency.

## Validation

Use the named metadata, product, or capture route. Use `just bench-*` only when
benchmark compilation or measurement is explicitly requested.

## Related

`Cargo.toml`, `src/lib.rs`, `src/output.rs`, `fixtures/`, `examples/`, and root
`Justfile` capture/benchmark routes.

## Escalate when

Evidence needs a correctness corpus, a public API change, or a new benchmark
identity/measurement lane.
