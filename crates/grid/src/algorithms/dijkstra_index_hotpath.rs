//! Private not-ready candidate: index-native Dijkstra hotpath for weighted grids.
//!
//! May be discarded later. No separate harness route; ordinary family gates only.

/// Stub for index-native neighbor traversal Dijkstra (not a public [`crate::Pathfinder`]).
#[allow(
    dead_code,
    reason = "private candidate is intentionally retained until promotion or discard"
)]
pub struct DijkstraIndexHotpathStub;

#[allow(
    dead_code,
    reason = "private candidate contract is intentionally retained until promotion or discard"
)]
impl DijkstraIndexHotpathStub {
    /// Stable candidate id in the weighted-grid lane catalog.
    pub const CANDIDATE_ID: &str = "weighted-grid/index-hotpath";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement index-native neighbor traversal and reusable workspace baseline.";
}
