//! Candidate stub for prepared geometry kernels on repeated polygonal fixed-source maps.
//!
//! Co-located with lane docs under `docs/lanes/repeated-polygonal-fixed-source/`.
//! Not a shipped solver.

/// Implementation stub for repeated polygonal prepared geometry work.
pub struct ContinuousMapPreparedGeometryKernelStub;

impl ContinuousMapPreparedGeometryKernelStub {
    /// Stable candidate id in the repeated polygonal fixed-source lane catalog.
    pub const CANDIDATE_ID: &str = "repeated-polygonal-fixed-source/prepared-geometry-kernel";
    /// Path to the owning lane specification.
    pub const LANE_SPEC: &str = "docs/lanes/repeated-polygonal-fixed-source/lane.md";
    /// Next implementation step declared by the lane plan.
    pub const NEXT_STEP: &str =
        "Build prepared scene geometry kernel with direct source-goal incumbent path.";
}
