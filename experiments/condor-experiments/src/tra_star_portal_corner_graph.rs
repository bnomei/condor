//! Candidate stub for prepared portal-corner graphs in exact navmesh TRA* routing.
//!
//! Co-located with lane docs under `docs/lanes/exact-navmesh-routing/`. Not a shipped solver.

/// Implementation stub for exact navmesh portal-corner graph work.
pub struct TRAStarPortalCornerGraphStub;

impl TRAStarPortalCornerGraphStub {
    /// Stable candidate id in the exact navmesh-routing lane catalog.
    pub const CANDIDATE_ID: &str = "exact-navmesh-routing/C001-portal-corner-graph";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/exact-navmesh-routing/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement prepared portal-corner visibility graph with exact overlay query.";
}
