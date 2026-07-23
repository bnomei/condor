//! Private not-ready candidate: successor-complete row-interval Anya search.
//!
//! Lives beside the ordinary Anya family. May be discarded after evaluation; no
//! separate feature, target, fixture, or harness route. Catalog id and next step
//! are stable identifiers for lane planning only.

/// Stub for any-angle successor-complete interval search (not a public pathfinder).
pub struct AnyaRowIntervalStub;

impl AnyaRowIntervalStub {
    /// Stable candidate id in the any-angle grid lane catalog.
    pub const CANDIDATE_ID: &str = "any-angle-grid/C001-row-interval-search";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement successor completeness with obstacle-boundary interval splitting.";
}
