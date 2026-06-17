# Requirements: 002-preprocessed-grid-foundation

R001: WHEN Condor exposes preprocessed static-grid search THE SYSTEM SHALL provide a public build-once/query-many contract that coexists with `Pathfinder`.

R002: WHEN a prepared grid is built THE SYSTEM SHALL expose build-time metadata separately from query-time `SearchStats`.

R003: WHEN a prepared grid is queried THE SYSTEM SHALL return normal `SearchResult` semantics for static 4-way grid requests.

R004: WHEN this foundation lands THE SYSTEM SHALL include focused tests, docs, and one capture/report example for the starter baseline.

R005: WHEN an existing hierarchical/HPA* prepared-grid implementation is present THE SYSTEM SHALL expose it through the neutral prepared-grid contract without replacing `Pathfinder`.

R006: WHEN prepared-grid evidence is published THE SYSTEM SHALL distinguish the pass-through baseline proof from the concrete HPA* consumer.

R007: THE SYSTEM SHALL NOT implement subgoal graphs, compressed path databases, or a new hierarchical acceleration family in this packet.
