//! Curated any-angle runtime facade.

pub use condor_grid::any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, has_line_of_sight,
};

/// Hidden oracle contracts retained for compatibility and exact solver checks.
#[doc(hidden)]
pub mod exact_oracle_v0 {
    pub use condor_grid::any_angle::exact_oracle_v0::{
        AnyAngleOracleDiagnostics, AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle,
        approximately_equal, canonicalize_grid_vertex, extract_boundary_edges, is_endpoint_valid,
        recompute_path_cost, sampling_segment_is_legal, segment_is_legal, validate_path,
        validate_sampling_path,
    };
}
