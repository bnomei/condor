# Design -- dynamic-navmesh-update-foundation-v0

## Summary

Add the first mutable navmesh update/requery substrate so Condor's navmesh lane
can move beyond exact static routing and narrow cache-policy descendants.

## Why this packet now

- The current navmesh lane is deep on exact and practical routing, but still
  largely static.
- Dynamic navmesh updates are a stronger future direction than continuing to
  subdivide waypoint policy.
- A foundation packet is needed before tactical descendants can be chosen
  honestly.

## Reuse-first plan

- Reuse current navmesh, prepared-navmesh, and `TRA*` routing surfaces.
- Reuse current capture/report patterns and fixture style rather than inventing
  a separate simulator.
- Reuse current public recommendation and scorecard conventions to classify the
  new lane once it exists.

## Implementation shape

1. Add a public navmesh-update model and prepared-data invalidation semantics.
2. Add one deterministic fixture pack for update plus requery cases.
3. Add one capture/report path for the dynamic lane.
4. Add docs that explain the dynamic extension and the future tactical opening.

## Verification plan

- `cargo test --test dynamic_navmesh_update_foundation_v0`
- `cargo run --example capture_dynamic_navmesh_report`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
