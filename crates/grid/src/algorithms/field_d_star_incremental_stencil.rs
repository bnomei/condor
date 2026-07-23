//! Private not-ready candidate: incremental stencil repair for Field D*.
//!
//! Lives beside the ordinary interpolated-replanning family. May be discarded after
//! evaluation; no public export, feature, fixture, or harness route.

/// Stub for incremental interpolation repair (not a public [`crate::InterpolatedGridReplanner`]).
pub struct FieldDStarIncrementalStencilStub;

impl FieldDStarIncrementalStencilStub {
    /// Stable candidate id in the interpolated dynamic-replanning lane catalog.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C001-incremental-stencil-repair";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement incremental interpolation repair with declared quality contract.";
}
