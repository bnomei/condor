# Tasks -- dynamic-navmesh-update-foundation-v0

Meta:
- Spec: dynamic-navmesh-update-foundation-v0 -- mutable navmesh update and requery substrate above the current exact/practical navmesh lane
- Depends on:
  - prepared-navmesh-foundation-v0
  - tra-star-v0
  - tra-star-waypoint-database-policy-profile-v1
- Global scope:
  - specs/11-dynamic-navmesh-update-foundation-v0/
  - src/
  - fixtures/
  - tests/
  - examples/
  - docs/
  - artifacts/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [ ] T001: Implement one bounded mutable-navmesh update and requery foundation over the current navmesh substrate (owner: unassigned) (scope: src/, fixtures/, tests/, examples/, docs/, artifacts/, README.md, specs/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Shift Condor's next navmesh wave from static exact/practical routing into update-aware routing. Keep the packet focused on update semantics, prepared-data invalidation, deterministic fixtures, and capture/report flow. Do not yet land tactical scoring families or local steering behavior.
  - Read_allowlist: specs/11-dynamic-navmesh-update-foundation-v0/, README.md, docs/grand-plan-v1.md, current navmesh and prepared-navmesh files in src/, current navmesh fixture and capture/report files in fixtures/, tests/, examples/
  - Reuse_targets: current Navmesh, PreparedNavmeshBuilder, TRAStarBuilder, existing navmesh fixtures and benchmark/report surfaces
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: 10-mapf-foundation-v0/T001
  - DoD: Condor exposes a bounded mutable navmesh update model, deterministic update plus requery fixtures exist, capture/report surfaces exist, and docs explain the extension from static to dynamic routing.
  - Validation: cargo test --test dynamic_navmesh_update_foundation_v0; cargo run --example capture_dynamic_navmesh_report; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet cannot stay bounded without selecting a tactical scoring family, or if the existing prepared-navmesh substrate cannot support explicit invalidation semantics cleanly.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` after the MAPF foundation.
