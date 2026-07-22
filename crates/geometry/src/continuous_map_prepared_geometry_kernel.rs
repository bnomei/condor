//! Candidate stub for prepared geometry kernels on repeated polygonal fixed-source maps.
//!
//! This remains private until it is implemented and promoted through the
//! ordinary geometry-family validation route.

/// Implementation stub for repeated polygonal prepared geometry work.
pub struct ContinuousMapPreparedGeometryKernelStub;

impl ContinuousMapPreparedGeometryKernelStub {
    /// Stable candidate id for the repeated polygonal fixed-source family.
    pub const CANDIDATE_ID: &str = "repeated-polygonal-fixed-source/prepared-geometry-kernel";
    /// Next implementation step before this candidate can be promoted.
    pub const NEXT_STEP: &str =
        "Build prepared scene geometry kernel with direct source-goal incumbent path.";
}
