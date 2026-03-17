# Design -- preprocessed-grid-foundation-v0

## Summary

Add the reusable static-grid preprocessing substrate that later acceleration
families can share, separating build-time artifacts from query-time behavior.

## Why this packet now

- Condor already has strong online grid coverage, but the next distinctive
  algorithm wave is likely preprocessing-heavy rather than another small online
  variant.
- Subgoal graphs, hierarchical abstraction, and path-database approaches all
  benefit from a shared preprocess/query foundation.
- A foundation packet is the smallest honest move before selecting one specific
  acceleration family.

## Reuse-first plan

- Reuse `Grid`, `Pathfinder`, and the current grid correctness/benchmark packs.
- Reuse existing public-readiness scorecard and stability patterns for
  documenting the new lane.
- Reuse current report and artifact export conventions rather than introducing a
  special-purpose benchmark pipeline.

## Implementation shape

1. Add one public preprocessing contract and result types for static-grid
   acceleration.
2. Add one starter reference surface that proves the contract shape without
   choosing a full descendant family.
3. Add one correctness pack and one benchmark/report pack for the new lane.
4. Add docs explaining how this lane differs from the existing online grid
   pathfinder lane.

## Verification plan

- `cargo test --test preprocessed_grid_foundation_v0`
- `cargo run --example capture_preprocessed_grid_report`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
