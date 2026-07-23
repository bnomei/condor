//! Private not-ready candidate: indexed lazy visibility graph for exact scenes.
//!
//! Not constructed, re-exported, or wired into the public polygonal surface.
//! Remains private until implemented and promoted through the ordinary
//! geometry-family validation route (not a separate experiment harness).

/// Implementation stub for polygonal indexed lazy visibility search.
///
/// Metadata only: `CANDIDATE_ID` and `NEXT_STEP` support portfolio bookkeeping
/// until a real online pathfinder exists.
pub struct VisibilityGraphLazyIndexedStub;

impl VisibilityGraphLazyIndexedStub {
    /// Stable candidate id for the exact polygonal-scene family.
    pub const CANDIDATE_ID: &str = "exact-polygonal-scene/indexed-lazy-reflex-vg";
    /// Next implementation step before this candidate can be promoted.
    pub const NEXT_STEP: &str =
        "Add conservative edge index and lazy edge generation under exact checks.";
}
