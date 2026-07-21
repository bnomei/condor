//! Candidate stub for successor-complete any-angle row-interval search (Anya-family).
//!
//! Co-located with lane docs under `docs/lanes/any-angle-grid/`. Not a shipped solver.

/// Implementation stub for any-angle successor-complete interval search.
pub struct AnyaRowIntervalV2Stub;

impl AnyaRowIntervalV2Stub {
    /// Stable candidate id in the any-angle grid lane catalog.
    pub const CANDIDATE_ID: &str = "any-angle-grid/C001-row-interval-search";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/any-angle-grid/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement successor completeness with obstacle-boundary interval splitting.";
}
