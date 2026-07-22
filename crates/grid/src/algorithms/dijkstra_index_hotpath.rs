//! Private, not-ready index-native Dijkstra candidate for the ordinary weighted-grid family.
//!
//! This may be discarded later. It has no separate harness route and is validated
//! only through the normal grid family gates.

/// Implementation stub for weighted-grid index-hotpath work.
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
