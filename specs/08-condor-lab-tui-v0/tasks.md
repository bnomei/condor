# Tasks -- condor-lab-tui-v0

Meta:
- Spec: condor-lab-tui-v0 -- one read-only terminal workspace over Condor's current public solver, fixture, and artifact surfaces
- Depends on:
  - community-benchmark-atlas-v0
  - solver-portfolio-api-v0
  - solver-portfolio-catalog-v0
  - solver-portfolio-catalog-export-v0
  - consumer-surface-index-v0
  - interpolated-replanning-capture-catalog-v0
  - benchmark-scorecard-v0
  - stability-matrix-v0
- Global scope:
  - specs/08-condor-lab-tui-v0/
  - src/
  - src/bin/
  - artifacts/
  - docs/
  - tests/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [ ] T001: Implement one bounded read-only Condor Lab TUI over the current public surfaces (owner: unassigned) (scope: src/, src/bin/, artifacts/, docs/, tests/, README.md, specs/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Productize the current README, recommendation, discovery, capture, and benchmark surfaces into one Ratatui workspace. The first packet must explicitly browse the normalized derived family and scenario substrate emitted by `community-benchmark-atlas-v0`, not assume vendored upstream corpus formats. Keep the first packet read-only. Do not execute live benchmarks or mutate artifacts from within the TUI.
  - Read_allowlist: specs/08-condor-lab-tui-v0/, specs/07-community-benchmark-atlas-v0/, docs/community-benchmark-derived-research-v0.md, README.md, docs/public-api-curation-v0.md, docs/quickstart-suite-v0.md, docs/benchmark-scorecard-v0.md, docs/stability-matrix-v0.md, docs/solver-portfolio-integration-guide-v0.md, src/solver_portfolio.rs, src/consumer_surface_index.rs, src/replanning_capture_catalog.rs, src/benchmark_scorecard.rs, src/stability_matrix.rs, artifacts/
  - Reuse_targets: SolverPortfolio, ConsumerSurfaceIndex, benchmark scorecard export, stability matrix export, replanning capture catalog export, community benchmark atlas derived family/scenario exports
  - Autonomy: high
  - Risk: medium
  - Complexity: high
  - Bundle_with: 12-benchmark-progress-tracker-v0/T001
  - DoD: users can launch a terminal workspace that browses current Condor surfaces, inspect metadata and suggested commands, navigate existing capture/benchmark rows, and browse normalized community benchmark derived family and scenario rows without mutating repo data.
  - Validation: cargo test --test condor_lab_tui_v0; cargo run --bin condor-lab -- --help; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires live execution orchestration, non-terminal rendering, direct third-party dataset acquisition logic in the TUI, or a new hosted persistence layer.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` next.
