# Design -- navmesh-exact-mesh-adapter-v0

## Summary

The repo now has a deterministic manual navmesh substrate plus a reusable exact
navmesh search/evaluator contract. The first `polyanya-v0` attempt showed that
those layers are still not enough: a naive algorithm-facing mesh adapter can
return a legal route on the starter bend fixture while still missing the exact
shortest path because portal-endpoint corner semantics are not preserved
truthfully.

This packet adds the missing adapter layer before another exact navmesh
algorithm attempt:

- stay on the current starter deterministic navmesh pack
- stay algorithm-agnostic
- freeze the portal-subsegment corner semantics the first exact navmesh
  algorithm needs
- expose deterministic validation so later navmesh algorithms reuse the same
  proof surface

## Proposed shape

- Reuse the current `Navmesh` substrate and exact fixture/oracle pack.
- Add a reusable exact adapter surface that converts the current manual
  navmesh into the geometry representation later exact navmesh algorithms need.
- Validate that the adapter preserves the correct turn/block semantics at
  portal endpoints before `polyanya-v0` is retried.

## Key design choices

Treat the adapter as a first-class packet instead of hiding it inside
`polyanya-v0`.

Why:

- the failed first wave already proved the adapter can be wrong while the
  public navmesh contract still looks valid
- the missing behavior is reusable across exact navmesh families, not unique
  to one algorithm
- a smaller bridge packet reduces the risk of another revert-prone algorithm
  attempt

Validate the bend/corner semantics directly.

Why:

- the starter bend fixture is already the smallest exact witness that exposes
  the portal-subsegment gap
- the next packet should lock the semantics that distinguish
  "legal portal-endpoint turn" from "illegal non-portal boundary continuation"
- exact route-class validation is more valuable here than broader corpus work

Keep the packet bounded and algorithm-free.

Why:

- the current question is representation correctness, not search strategy
- benchmark/report widening would hide the true blocker
- `polyanya-v0` can be retried honestly once the adapter is known-good

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
