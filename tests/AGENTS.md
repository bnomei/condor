# Root product-surface tests

## Mission

Verify the published `condor` facade exactly as a downstream application uses it.

## Scope

The explicit `product_surface` target in `tests/product_surface.rs` and its
private modules cover public imports, owner-type identity, quickstarts, and
`SolverPortfolio` contracts.

## Do

- Exercise documented `condor::{...}` imports and frozen compatibility paths.
- Add valid root coverage to an existing `tests/product_surface/` module.

## Do not

- Do not add algorithm behavior, fixtures, artifacts, or candidate routes here.
- Do not path-link owner-domain tests or add another root integration target.

## Validation

Use `just test-product-surface` and `just clippy-target product_surface`.

## Related

`Cargo.toml`, `tests/product_surface.rs`, `src/AGENTS.md`, `examples/`, and
`README.md` define this consumer contract.

## Escalate when

The requested assertion belongs to an owner crate, harness conformance, or
bench evidence rather than the published consumer facade.
