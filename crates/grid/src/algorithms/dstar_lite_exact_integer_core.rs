//! Private not-ready candidate: exact-integer D* Lite core for dynamic replanning.
//!
//! Lives beside the ordinary D* Lite / LPA* family. May be discarded after evaluation;
//! no public export, feature, fixture, or harness route.

/// Stub for exact-integer cost-domain dynamic replanning (not a public [`crate::GridReplanner`]).
pub struct DStarLiteExactIntegerCoreStub;

impl DStarLiteExactIntegerCoreStub {
    /// Stable candidate id in the dynamic grid-replanning lane catalog.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C001-exact-integer-core";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Replace float labels with exact integer cost domain and generation-aware frontier.";
}
