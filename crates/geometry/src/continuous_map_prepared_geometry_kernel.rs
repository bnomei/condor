//! Private not-ready candidate: prepared geometry kernel for fixed-source maps.
//!
//! Not constructed, re-exported, or wired into the public polygonal surface.
//! Remains private until implemented and promoted through the ordinary
//! geometry-family validation route (not a separate experiment harness).

/// Implementation stub for repeated polygonal prepared geometry work.
///
/// Metadata only: `CANDIDATE_ID` and `NEXT_STEP` support portfolio bookkeeping
/// until a real preprocess/query surface exists.
pub struct ContinuousMapPreparedGeometryKernelStub;

impl ContinuousMapPreparedGeometryKernelStub {
    /// Stable candidate id for the repeated polygonal fixed-source family.
    pub const CANDIDATE_ID: &str = "repeated-polygonal-fixed-source/prepared-geometry-kernel";
    /// Next implementation step before this candidate can be promoted.
    pub const NEXT_STEP: &str =
        "Build prepared scene geometry kernel with direct source-goal incumbent path.";
}
