//! Private candidate for prepared portal-corner graphs in TRA* routing.
//!
//! It shares the ordinary navmesh algorithm tree and validation route. It is
//! not implemented or supported yet and may be discarded without promotion.

/// Implementation stub for exact navmesh portal-corner graph work.
pub struct TRAStarPortalCornerGraphStub;

impl TRAStarPortalCornerGraphStub {
    /// Local identity while the candidate remains private.
    pub const CANDIDATE_ID: &str = "tra-star-portal-corner-graph";
    /// Next implementation step if this candidate is ever promoted.
    pub const NEXT_STEP: &str =
        "Implement prepared portal-corner visibility graph with exact overlay query.";
}
