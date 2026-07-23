//! Private candidate contract: incremental stencil repair for Field D*.
//!
//! **Hypothesis:** retaining interpolation labels and a repair frontier across
//! updates can reduce recomputation while preserving the declared stencil
//! recurrence contract.
//!
//! **Non-negotiable behavior:** match the cold solver for that same recurrence,
//! retaining the distinction between partial, fallback, and no-path outcomes.
//! Fixture-witness parity is not a claim of globally continuous optimality; keep
//! the existing quality class and contract labels honest.
//!
//! **Evidence and promotion:** use the ordinary `replanning` target
//! (`just test-fast replanning`) while implementing, then require the owner
//! conformance route (`just test-replanning-conformance`) and reproducible
//! update-locality evidence. This is private and has no candidate-specific
//! feature, fixture, target, or harness route.

/// Metadata-only stub for incremental interpolation repair.
///
/// It is not a public [`crate::InterpolatedGridReplanner`] until its
/// source-local contract has passed its promotion bar.
pub struct FieldDStarIncrementalStencilStub;

impl FieldDStarIncrementalStencilStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C001-incremental-stencil-repair";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement incremental interpolation repair with declared quality contract.";
}
