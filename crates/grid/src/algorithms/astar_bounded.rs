//! Private not-ready candidate: bounded-escape A* for the static-grid family.
//!
//! May be discarded later. No separate harness route; ordinary family gates only.

/// Stub for expansion-budgeted A* with exact fallback handoff (not a public [`crate::Pathfinder`]).
#[allow(
    dead_code,
    reason = "private candidate is intentionally retained until promotion or discard"
)]
pub struct AStarBoundedStub;

#[allow(
    dead_code,
    reason = "private candidate contract is intentionally retained until promotion or discard"
)]
impl AStarBoundedStub {
    /// Stable candidate id in the static unweighted-grid lane catalog.
    pub const CANDIDATE_ID: &str = "static-unweighted-grid/bounded-astar-escape";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement deterministic expansion budget and exact fallback handoff.";
}
