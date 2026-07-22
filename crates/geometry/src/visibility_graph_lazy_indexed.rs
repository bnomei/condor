//! Candidate stub for indexed lazy visibility graphs on exact polygonal scenes.
//!
//! This remains private until it is implemented and promoted through the
//! ordinary geometry-family validation route.

/// Implementation stub for polygonal indexed lazy visibility search.
pub struct VisibilityGraphLazyIndexedStub;

impl VisibilityGraphLazyIndexedStub {
    /// Stable candidate id for the exact polygonal-scene family.
    pub const CANDIDATE_ID: &str = "exact-polygonal-scene/indexed-lazy-reflex-vg";
    /// Next implementation step before this candidate can be promoted.
    pub const NEXT_STEP: &str =
        "Add conservative edge index and lazy edge generation under exact checks.";
}
