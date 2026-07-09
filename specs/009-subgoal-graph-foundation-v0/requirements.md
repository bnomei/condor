# Requirements: 009-subgoal-graph-foundation-v0

Roadmap group: `G-PREP-GRID` (`docs/ROADMAP.md`). Wave C default after Wave A/B measurement exists.

R001: WHEN prepared static-grid acceleration expands THE SYSTEM SHALL add a `SubgoalGraphBuilder` (or equivalent) that implements `PreprocessedGridBuilder` / `PreparedGridSearch` without replacing `Pathfinder`.

R002: WHEN a subgoal-graph map is built THE SYSTEM SHALL record build metadata separately from query `SearchStats`, including build-cost signals suitable for honest comparison.

R003: WHEN subgoal-graph evidence is published THE SYSTEM SHALL provide a capture lane (example + report) and docs that do not claim false acceleration versus A*/JPS/HPA* without measured packs.

R004: THE SYSTEM SHALL NOT implement compressed path databases, dynamic map edits inside this surface, MAPF, or Criterion promotion claims beyond what capture evidence supports.
