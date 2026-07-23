# Contributing

Condor keeps durable contributor guidance in this file, the root README,
`ARCHITECTURE.md`, the `Justfile`, and the owning source. The ignored `docs/`
directory is a local notebook for design exploration and is not required by a
clean clone, package, build, test, example, catalog, or release workflow.

## Working boundaries

Start at the nearest `AGENTS.md` before changing a directory. It gives the
local mission, allowed scope, non-goals, narrow validation route, related
source, and escalation boundary. Root `AGENTS.md` supplies repository-wide
consumer, dependency, and safety rules; a local guide can add constraints but
cannot relax them.

- Runtime algorithms live in their owning crate under `crates/`; the root
  `src/` facade only curates the public `condor` API and its deliberate
  root-owned contracts.
- Root `tests/` and `examples/` exercise the published consumer surface.
  Runtime behavior belongs beside its owner, not in another root target.
- `condor-harness` owns shared correctness corpora, fixture provenance,
  conformance, and opt-in oracle evidence. `condor-bench` owns benchmark lanes,
  captures, reports, and catalog data. `condor-lab` only presents bench-owned
  catalog data.
- Generated evidence belongs below ignored `target/condor/`; do not commit it.

## Repository ownership

Runtime implementations belong to their domain crates under `crates/`.
Shared fixture loaders and correctness corpora belong to `condor-harness`;
benchmarks, reports, and catalogs belong to `condor-bench`.

Algorithm candidates are ordinary private modules beside their mature family
implementations. Keep them unreexported until an explicit promotion decision,
and exercise them through that family's ordinary source validation route. Use
harness conformance only when the mature family already needs corpus-backed
evidence; do not add an experiment workspace package, lane manifest, fixture,
or parallel test route.

## Validation

Use the narrow checked-in `Justfile` recipe for the owner you changed. Normal
edit-loop validation is `just format-check`, then the owner test and Clippy
route. For explicit integration targets, use `just test-fast <target>` and
`just clippy-target <target>`; focused any-angle work instead uses
`just test-any-angle-case <filter>`. Root consumer-surface work uses
`just test-product-surface`, `just clippy-target product_surface`, and, when
feature exposure changes, `just check-root-lib-all-features`.

Exact oracle, stress, full-suite, and benchmark measurement routes are opt-in.
Do not substitute a broad raw Cargo command when a narrow checked-in route
exists; see `just --list` for named commands.

Before release or final migration handoff, run the repository's required
formatting and full Clippy gates, the relevant owner tests, doctests, and the
architecture check. Release readiness also requires reviewing the generated
benchmark scorecard and stability matrix, confirming public examples, and
regenerating the release-readiness catalog below `target/condor/`.

## Dependencies and security

Prefer small dependency updates and commit `Cargo.lock` whenever resolution
changes. Use `cargo update -p <crate>` for a targeted advisory or compatibility
update. CI uses `cargo audit --deny warnings` for RustSec advisories. If an
advisory cannot be fixed immediately, document the reason in the change and
prefer a narrow, expiring ignore tied to a tracking issue over a permanent
suppression.
