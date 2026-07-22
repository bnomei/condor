//! Private, not-ready D* Lite candidate.
//!
//! This ordinary dynamic-replanning family module may be discarded; it has no
//! public export or dedicated route.

/// Implementation stub for dynamic replanning exact integer core work.
pub struct DStarLiteExactIntegerCoreStub;

impl DStarLiteExactIntegerCoreStub {
    /// Stable candidate id in the dynamic grid-replanning lane catalog.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C001-exact-integer-core";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Replace float labels with exact integer cost domain and generation-aware frontier.";
}
