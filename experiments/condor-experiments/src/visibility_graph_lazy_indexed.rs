//! Candidate stub for indexed lazy visibility graphs on exact polygonal scenes.
//!
//! Co-located with lane docs under `docs/lanes/exact-polygonal-scene/`. Not a shipped solver.

/// Implementation stub for polygonal indexed lazy visibility search.
pub struct VisibilityGraphLazyIndexedStub;

impl VisibilityGraphLazyIndexedStub {
    /// Stable candidate id in the exact polygonal-scene lane catalog.
    pub const CANDIDATE_ID: &str = "exact-polygonal-scene/indexed-lazy-reflex-vg";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/exact-polygonal-scene/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Add conservative edge index and lazy edge generation under exact checks.";
}
