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
  either.
- Do not reintroduce a Path Lab IR emitter or LDtk writer; Path Lab scenarios
  are committed LDtk under `tools/condor-path-lab/corpus/`.

## Validation

Use the narrow named conformance/story route. Exact oracle and stress routes are
opt-in; do not broaden them for routine edits.

## Related

`Cargo.toml`, `src/lib.rs`, `fixtures/`, `tests/`, and root `Justfile` routes
such as `test-navmesh-conformance` and `test-navmesh-oracles`.

## Escalate when

Fixture provenance would cross into a runtime crate, or a requested check has
no narrow checked-in route.
