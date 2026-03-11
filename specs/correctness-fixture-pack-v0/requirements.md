# Requirements -- correctness-fixture-pack-v0

## Scope

Add the first integration-style correctness fixture pack for the current public
pathfinding API without changing movement semantics or weighted behavior.

## Requirements

R001. WHEN the system validates a reachable unique-path toy fixture, THE SYSTEM
SHALL assert path validity, exact optimal cost, and exact path shape.

R002. WHEN the system validates an unreachable toy fixture, THE SYSTEM SHALL
assert that no path is returned and that the no-path result remains explicit and
non-bogus.

R003. WHEN the system validates a multi-shortest-path toy fixture, THE SYSTEM
SHALL assert path validity and exact optimal cost without requiring one
arbitrary canonical step sequence.

R004. WHEN the system validates a structural chokepoint toy fixture, THE SYSTEM
SHALL assert a correct path through constrained structure while allowing
non-canonical path shape only where the fixture intentionally permits ties.

R005. WHILE weighted pathfinding is not part of the public contract, THE SYSTEM
SHALL defer executable weighted correctness fixtures and document that deferral
in the test pack.

R006. WHEN the starter correctness fixture pack is added, THE SYSTEM SHALL
implement it using the existing public API in a way that can grow into a larger
fixture pack later.
