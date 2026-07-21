//! Candidate stub for exact-integer D* Lite cores on dynamic grid replanning.
//!
//! Co-located with lane docs under `docs/lanes/dynamic-grid-replanning/`.
//! Not a shipped solver.

/// Implementation stub for dynamic replanning exact integer core work.
pub struct DStarLiteExactIntegerCoreStub;

impl DStarLiteExactIntegerCoreStub {
    /// Stable candidate id in the dynamic grid-replanning lane catalog.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C001-exact-integer-core";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/dynamic-grid-replanning/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Replace float labels with exact integer cost domain and generation-aware frontier.";
}
