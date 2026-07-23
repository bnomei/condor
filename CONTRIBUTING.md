# Contributing

Condor keeps durable contributor guidance in this file, the root README,
`ARCHITECTURE.md`, the `Justfile`, and the owning source. The ignored `docs/`
directory is a local notebook for design exploration and is not required by a
clean clone, package, build, test, example, catalog, or release workflow.

## Repository ownership

Runtime implementations belong to their domain crates under `crates/`.
Shared fixture loaders and correctness corpora belong to `condor-harness`;
benchmarks, reports, and catalogs belong to `condor-bench`. Generated evidence
is written below ignored `target/condor/` and is never a committed input.

Algorithm candidates are ordinary private modules beside their mature family
implementations. Keep them unreexported until an explicit promotion decision,
and exercise them through the owning family's existing harness and validation
route. Do not add an experiment workspace package, lane manifest, or parallel
test route.

## Validation

Use the narrow checked-in `Justfile` recipe for the owner you changed. Normal
edit-loop validation is `just format-check`, the relevant `just test-fast
<target>` (or the focused any-angle selector), and `just clippy-target
<target>`. Exact oracle, stress, full-suite, and benchmark measurement routes
are opt-in; see `just --list` for their named commands.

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
