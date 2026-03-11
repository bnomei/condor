# Requirements -- path-validation-helpers-v0

## Scope

Add reusable integration-test helpers for the current `v0` correctness oracle
so later pathfinding algorithms can share valid-path, exact-cost, and no-path
assertions without copying fixture logic.

## Requirements

R001. WHEN integration tests validate a found path on the current uniform-cost
4-way grid model, THE SYSTEM SHALL provide a reusable helper that asserts the
requested start and goal, in-bounds steps, traversable steps, and one-cell
cardinal adjacency.

R002. WHEN integration tests validate an exact shortest-path cost under the
current `SearchResult` contract, THE SYSTEM SHALL provide a reusable helper
that asserts the result is found and that `path_cost` matches the expected
value.

R003. WHEN integration tests validate a no-path result under the current
`SearchResult` contract, THE SYSTEM SHALL provide a reusable helper that
asserts the result is not found, that no path object is returned, and that
`path_cost` is absent.

R004. WHEN helper assertions fail, THE SYSTEM SHALL include algorithm- and
fixture-level context in the failure message so multi-algorithm test output
remains readable.

R005. WHEN the starter correctness fixture pack runs, THE SYSTEM SHALL consume
the new helpers without weakening the current assertions or reducing algorithm
coverage.
