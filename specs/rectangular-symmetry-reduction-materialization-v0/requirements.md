# Requirements -- rectangular-symmetry-reduction-materialization-v0

## Scope

Reduce `RectangularSymmetryReduction` runtime overhead by materializing the
reduced room structure once per search and reusing it instead of repeatedly
discovering equivalent room geometry during expansion.

## Requirements

R001. WHEN `RectangularSymmetryReduction` searches the current uniform-cost
4-way grid model, THE SYSTEM SHALL build its room decomposition and reduced-room
connectivity representation once per query and reuse that representation for the
duration of the search.

R002. WHEN the materialized representation enumerates kept room nodes, macro
targets, or query-specific adapter edges, THE SYSTEM SHALL avoid repeated
full-room perimeter scans during every frontier expansion for the same logical
connectivity.

R003. WHEN the materialized representation changes the internal search flow,
THE SYSTEM SHALL preserve the existing public `SearchResult` contract,
including exact shortest-path or no-path behavior on the current uniform-cost
4-way grid model.

R004. WHEN `RectangularSymmetryReduction` reconstructs a path from a
materialized reduced graph, THE SYSTEM SHALL return an exact cardinal step
sequence so the existing path-validation helpers and shared correctness fixture
pack remain valid without weaker assertions.

R005. WHEN `RectangularSymmetryReduction` reports stats after materialization,
THE SYSTEM SHALL continue to expose deterministic `path_cost` and
`visited_nodes` values through the existing `SearchStats` surface.

R006. WHEN the materialization packet lands, THE SYSTEM SHALL keep
`RectangularSymmetryReduction` wired into the existing correctness and
benchmark/report flow without changing the frozen scenario-pack format or the
canonical report schema.

R007. WHEN the materialized implementation is ready for comparison, THE SYSTEM
SHALL support a fresh report-capture wave against the current `v0` scenario pack
so the bakeoff loop can decide whether the structural refactor is a keep.
