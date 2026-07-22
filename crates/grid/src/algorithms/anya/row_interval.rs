//! Private, not-ready row-interval candidate for the ordinary Anya family.
//!
//! This candidate may be discarded after evaluation. It has no separate feature,
//! target, fixture, or harness route; normal Anya validation covers its placement.

/// Implementation stub for any-angle successor-complete interval search.
pub struct AnyaRowIntervalStub;

impl AnyaRowIntervalStub {
    /// Stable candidate id in the any-angle grid lane catalog.
    pub const CANDIDATE_ID: &str = "any-angle-grid/C001-row-interval-search";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement successor completeness with obstacle-boundary interval splitting.";
}
