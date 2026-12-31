//! Find polylines between grid vertices using Euclidean distance.
//!
//! Use [`AnyAnglePathfinder`] with [`crate::Anya`], [`crate::ThetaStar`] or
//! [`crate::LazyThetaStar`] to search a grid. Use [`shortcut_waypoints`] when
//! the route already exists and only a subsequence of its stops may be kept.

pub use condor_grid::any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, ShortcutError,
    WaypointShortcut, has_line_of_sight, shortcut_waypoints,
};

/// Frozen compatibility path for in-tree differential tests of any-angle solvers.
#[doc(hidden)]
pub mod exact_oracle_v0 {
    pub use condor_grid::any_angle::exact_oracle_v0::{
        AnyAngleOracleDiagnostics, AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle,
        approximately_equal, canonicalize_grid_vertex, extract_boundary_edges, is_endpoint_valid,
        recompute_path_cost, sampling_segment_is_legal, segment_is_legal, validate_path,
        validate_sampling_path,
    };
}
