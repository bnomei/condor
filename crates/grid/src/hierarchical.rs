//! Cluster abstraction and path refinement for repeated searches on a static grid.
//!
//! [`crate::HPAStarBuilder`] requires unit entry costs and implements both
//! [`HierarchicalGridBuilder`] and [`crate::PreprocessedGridBuilder`]. Both
//! produce the same map. The latter also works with non-hierarchical builders.

use crate::{
    grid::Grid,
    point::Point,
    search::{SearchRequest, SearchResult},
};

/// Builds a reusable graph of connections between grid clusters.
///
/// The builder determines the cluster layout and which crossings to retain.
/// Rebuild after an edit to include it in subsequent searches.
pub trait HierarchicalGridBuilder {
    /// Immutable hierarchical map produced by this builder.
    type Map: PreparedHierarchicalGrid;

    /// Stable builder identity for reports and portfolios.
    fn name(&self) -> &'static str;

    /// Snapshot `grid` into a prepared hierarchical map.
    ///
    /// # Errors
    ///
    /// Returns [`HierarchicalGridBuildError`] if the grid exceeds the builder's
    /// size limit or violates its cost model. HPA* checks the padded size before
    /// checking walkable cells for non-unit entry costs.
    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, HierarchicalGridBuildError>;
}

/// Immutable hierarchical map that answers point-to-point grid searches.
///
/// Searches refine the selected abstract edges into individual grid steps.
pub trait PreparedHierarchicalGrid {
    /// Stable map identity (usually the builder name).
    fn name(&self) -> &'static str;

    /// Searches the snapshot using the request's endpoints and budget.
    ///
    /// Invalid endpoints and exhausted budgets are errors, not no-path results.
    /// The concrete map defines how abstract visits and expansions are counted.
    fn search(&self, request: SearchRequest) -> SearchResult;
}

/// Invalid cluster settings, unsupported grid dimensions or non-unit entry costs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum HierarchicalGridBuildError {
    /// Cluster width/height must be positive for HPA*-style builders.
    #[error("HPA* cluster size must be greater than zero")]
    InvalidClusterSize,
    /// First walkable cell in row-major order whose entry cost is not one.
    #[error("HPA* supports only uniform-cost grids; cell {point:?} has traversal cost {cost}")]
    NonUniformCost { point: Point, cost: usize },
    /// The grid plus a one-cell border must have fewer than 2^31 cells.
    #[error(
        "HPA* supports fewer than 2^31 cells including a one-cell border; got a {width}x{height} grid"
    )]
    GridTooLarge { width: usize, height: usize },
}
