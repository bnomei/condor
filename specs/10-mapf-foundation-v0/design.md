# Design -- mapf-foundation-v0

## Summary

Add the first bounded classical MAPF substrate for Condor: problem types,
plan-validation rules, starter fixtures, and benchmark/report routing.

## Why this packet now

- MAPF now has mature shared terminology and benchmark sets.
- It is a clear future branch that is more strategically valuable than more
  single-agent micro-descendants.
- Condor already has strong single-agent grid foundations that can support a
  benchmark-compatible MAPF layer.

## Reuse-first plan

- Reuse current grid coordinates and static-map substrate where possible.
- Reuse current benchmark/report patterns rather than building an entirely new
  evaluator architecture.
- Reuse the new community atlas work for MAPF benchmark provenance instead of
  adding a one-off import path.

## Implementation shape

1. Add MAPF problem-model types and conflict/objective enums.
2. Add plan validation helpers for multi-agent collision checks and objective
   scoring.
3. Add starter MAPF fixture loading and a benchmark/report capture path.
4. Add docs that fix the current MAPF assumption set before solver work starts.

## Verification plan

- `cargo test --test mapf_foundation_v0`
- `cargo run --example capture_mapf_report`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
