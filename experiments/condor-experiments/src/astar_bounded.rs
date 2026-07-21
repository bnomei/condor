//! Candidate stub for bounded-escape A* on static unweighted grids.
//!
//! Co-located with lane docs under `docs/lanes/static-unweighted-grid/`. Not a shipped solver.

/// Implementation stub for bounded A* candidate work.
pub struct AStarBoundedStub;

impl AStarBoundedStub {
    /// Stable candidate id in the static unweighted-grid lane catalog.
    pub const CANDIDATE_ID: &str = "static-unweighted-grid/bounded-astar-escape";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/static-unweighted-grid/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement deterministic expansion budget and exact fallback handoff.";
}
