//! Grid-domain substrate for discrete pathfinding.
//!
//! The public facade re-exports these types for compatibility while this crate
//! owns their implementation.

#![forbid(unsafe_code)]

pub mod algorithms;
pub mod grid;
pub mod hierarchical;
pub mod path;
pub mod point;
pub mod preprocessed_grid;
pub mod search;

pub use algorithms::astar::{AStar, AStarDiagnostics, AStarInspection};
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::hpa_star::{HPAStarBuilder, PreparedHPAStar};
pub use algorithms::jps_plus::{JpsPlusBuilder, PreparedJpsPlus};
pub use algorithms::jump_point_search::{
    JumpPointSearch, JumpPointSearchDiagnostics, JumpPointSearchInspection,
};
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use algorithms::subgoal_graph::{PreparedSubgoalGraph, SubgoalGraphBuilder};
pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
pub use hierarchical::{
    HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid,
};
pub use path::{Path, PathBuildError};
pub use point::Point;
pub use preprocessed_grid::{
    PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
    PreprocessedGridMetadata, StaticPreparedGrid, StaticPreparedGridBuilder,
};
pub use search::{
    GridSearchError, Pathfinder, SearchOutcome, SearchPathCost, SearchRequest, SearchResult,
    SearchStats, SearchVisitStats,
};
