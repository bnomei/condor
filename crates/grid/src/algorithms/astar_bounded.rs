//! Private, not-ready bounded-escape A* candidate for the ordinary static-grid family.
//!
//! This may be discarded later. It has no separate harness route and is validated
//! only through the normal grid family gates.

/// Implementation stub for bounded A* candidate work.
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
