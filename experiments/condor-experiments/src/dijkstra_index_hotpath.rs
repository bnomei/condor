//! Candidate stub for index-native Dijkstra hotpaths on weighted grids.
//!
//! Co-located with lane docs under `docs/lanes/weighted-grid/`. Not a shipped solver.

/// Implementation stub for weighted-grid index-hotpath work.
pub struct DijkstraIndexHotpathStub;

impl DijkstraIndexHotpathStub {
    /// Stable candidate id in the weighted-grid lane catalog.
    pub const CANDIDATE_ID: &str = "weighted-grid/index-hotpath";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/weighted-grid/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement index-native neighbor traversal and reusable workspace baseline.";
}
