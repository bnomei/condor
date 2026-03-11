# Correctness and Oracle v0

This document is the output artifact for `correctness-oracle-matrix/C001`.
It defines what `condor` will mean by "correct" before the project starts
comparing faster algorithms on larger corpora.

## 1. Purpose

The correctness lane exists to prevent the project from optimizing against
ambiguous success criteria.

`v0` should answer:

- what counts as a valid path
- when we require exact optimality
- when exact path shape matters and when it does not
- how no-path cases are represented
- which fixture classes belong in correctness before they belong in benchmarks

## 2. Core Assumptions for v0

Until a later loop changes them explicitly, `v0` correctness assumes:

- movement is 4-way cardinal
- blocked cells are not traversable
- unweighted shortest-path behavior is the baseline
- weighted fixtures are allowed in the taxonomy but deferred until weighted algorithms land
- correctness judgments are made on small deterministic fixtures before benchmark-scale maps

## 3. What Counts as a Valid Path

A returned path is valid only if all of the following hold:

- it starts at the requested start coordinate
- it ends at the requested goal coordinate
- every step stays inside map bounds
- every step lands on a traversable cell
- every adjacent pair of steps respects the active movement model

For `v0`, that means every move must be one cardinal step away.

## 4. Oracle Levels

Not every fixture should assert the same thing.
`v0` uses three oracle levels.

### Level A: Exact path and exact cost

Use when:

- the map is tiny
- the shortest path is unique or intentionally canonical
- the path shape itself is important to the test

Good fit:

- straight paths
- single-gap walls
- narrow corridor turns

### Level B: Exact optimal cost, non-canonical path shape

Use when:

- multiple equally short paths may exist
- we still want to prove optimality
- path shape would make the test brittle

Good fit:

- symmetric open areas
- multiple-equal-shortest-path fixtures
- small chokepoint maps with alternate equal-cost entries

### Level C: Reachability or no-path correctness

Use when:

- the key question is whether a path exists
- exact cost is not the main point
- the fixture is better used as a structural smoke case

Good fit:

- disconnected islands
- boxed goals
- smoke variants of larger deterministic synthetic maps

## 5. Tie Handling Policy

Tie handling must not force one arbitrary shortest path unless the fixture is
explicitly designed to do so.

Rules:

- if a fixture has one intended canonical path, use Level A
- if multiple shortest paths are acceptable, use Level B
- for Level B, assert optimal cost and validity, not exact step sequence
- benchmark fixtures should never fail just because a different but equally valid shortest path was returned

## 6. No-Path Policy

No-path fixtures are first-class correctness cases.

For a no-path result to be correct:

- the algorithm must report that no path exists
- it must not return a bogus path
- it may still report search stats

Tests should prefer explicit no-path assertions over inferring no-path from an
empty or malformed path shape.

## 7. v0 Fixture Classes

These fixture classes should exist before broad benchmark comparison begins.

### Class 1: Reachable unique-path toys

Purpose:

- exact path-shape validation

Examples:

- straight path
- single-gap wall
- narrow corridor turn

Oracle level:

- Level A

### Class 2: Unreachable toys

Purpose:

- prove no-path behavior

Examples:

- unreachable split
- boxed goal
- disconnected island

Oracle level:

- Level C

### Class 3: Multi-shortest-path toys

Purpose:

- prevent brittle path-shape tests when many answers are equally correct

Examples:

- open-room symmetry
- tie-heavy crossroad
- multiple-equal-shortest-path fixtures

Oracle level:

- Level B

### Class 4: Structural chokepoint cases

Purpose:

- validate that an algorithm still returns a correct path through constrained structure

Examples:

- bottleneck corridor
- single bridge
- sparse island connector

Oracle level:

- Level A for tiny cases
- Level B for symmetric variants

### Class 5: Weighted detour toys

Purpose:

- reserve correctness space for Dijkstra or A*

Examples:

- short geometric route with higher cost
- longer geometric detour with lower total cost

Oracle level:

- Level B once weighted support lands

Status:

- deferred from executable tests until weighted semantics are implemented

## 8. Mapping to Corpus v0

The current corpus policy in `docs/map-corpus-v0.md` maps cleanly into
correctness work:

- Tier 0 -> main source for Level A, B, and C correctness fixtures
- Tier 1 -> only small deterministic smoke fixtures should enter correctness in `v0`
- Tier 2 -> benchmark-first, not correctness-first
- Tier 3 -> deferred
- Tier 4 -> selective correctness use when the case is small and intentional

## 9. Assertions by Fixture Type

Use this matrix when writing tests:

| Fixture class | Path validity | Exact cost | Exact path shape | No-path assertion |
| --- | --- | --- | --- | --- |
| Reachable unique-path toys | required | required | required | n/a |
| Unreachable toys | n/a | n/a | n/a | required |
| Multi-shortest-path toys | required | required | not required | n/a |
| Structural chokepoints | required | usually required | only when unique | n/a |
| Weighted detour toys | required | required | not required | n/a |

## 10. Spec Candidates

This loop now has two clean spec candidates:

- `correctness-fixture-pack-v0`: implement the first starter correctness fixtures
- `path-validation-helpers-v0`: shared helpers for valid-path, exact-cost, and no-path assertions

## 11. Decision Summary

Keep:

- three oracle levels
- explicit tie-handling rules
- correctness-first use of Tier 0 fixtures
- deferred executable weighted fixtures until weighted algorithms exist

Reject for now:

- forcing exact path shape on every shortest-path fixture
- mixing large benchmark fixtures into correctness by default
- writing weighted correctness tests before weighted semantics are part of the public contract
