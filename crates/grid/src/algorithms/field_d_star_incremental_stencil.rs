//! Private, not-ready Field D* candidate.
//!
//! This ordinary interpolated-replanning family module may be discarded; it has
//! no public export or dedicated route.

/// Implementation stub for interpolated incremental stencil repair.
pub struct FieldDStarIncrementalStencilStub;

impl FieldDStarIncrementalStencilStub {
    /// Stable candidate id in the interpolated dynamic-replanning lane catalog.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C001-incremental-stencil-repair";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Implement incremental interpolation repair with declared quality contract.";
}
