# Condor Lab

## Mission

Provide a private, deterministic, read-only terminal UI over bench-owned
developer catalog surfaces.

## Scope

Presentation, grouping, navigation, summaries, and terminal rendering belong
here; `condor-bench` supplies the catalog projection.

## Do

- Keep the model deterministic and able to render without generated evidence.
- Render logical evidence IDs and bench-owned catalog data.

## Do not

- Do not add root facade, domain-crate, fixture, or benchmark-runner dependencies.
- Do not parse generated JSON, require evidence files, execute benchmarks,
  download data, or mutate output.

## Validation

Use `just test-condor-lab`; use `just test-condor-lab-empty-evidence` for the
no-generated-output contract.

## Related

`Cargo.toml`, `src/lib.rs`, `tests/condor_lab_tui.rs`, shared chrome in
`tools/condor-tui`, and `dev/condor-bench/src/solver_portfolio.rs`.

## Escalate when

The UI would need a domain algorithm, generated file, mutable state, or a new
catalog contract rather than an existing bench projection.
