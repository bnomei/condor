# Harness crate

## Mission

Own private shared corpus loading, fixture provenance, conformance, and opt-in
oracle evidence in `condor-harness`.

## Scope

Package-local fixtures, conformance aggregators, story coverage, and oracle
helpers belong here; runtime algorithms remain in their owner crates.

## Do

- Load authoritative fixtures from this package's `fixtures/` tree.
- Keep corpus-backed conformance and named oracle differentials in their
  existing harness targets.

## Do not

- Do not restore a normal root-facade dependency or blanket re-export.
- Do not add runtime algorithms, Criterion work, capture reports, root fixtures,
  or tracked generated artifacts.
- Do not depend on `condor-path-lab`. Path Lab must not depend on this crate
  either; the packages meet only through an ephemeral stdout IR at build time.

## Path Lab corpus export boundary (D03)

When emitting corpora for Path Lab (G5+ `path_lab_export` / emit example):

- call only public harness loaders;
- write versioned JSONL (`condor-path-lab-corpus-ir` v1) to **stdout**;
- write diagnostics to stderr;
- never open LDtk, never take a Cargo edge to Path Lab, never write durable IR
  next to fixtures.

Path Lab owns the IR schema file, conversion registry, and LDtk writer.
Generated LDtk under `tools/condor-path-lab/corpus/` is the durable product
input; expected costs, witness paths, expected plans, and update timelines stay
harness-only.

## Validation

Use the narrow named conformance/story route. Exact oracle and stress routes are
opt-in; do not broaden them for routine edits.

Path Lab IR emitter: `cargo test -p condor-harness --lib path_lab_export` and
`cargo run -p condor-harness --example emit_path_lab_corpus -- <selection>`.

## Related

`Cargo.toml`, `src/lib.rs`, `fixtures/`, `tests/`, and root `Justfile` routes
such as `test-navmesh-conformance` and `test-navmesh-oracles`.

## Escalate when

Fixture provenance would cross into a runtime crate, or a requested check has
no narrow checked-in route.
