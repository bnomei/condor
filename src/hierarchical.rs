//! Build-once hierarchical grid preprocess and query contracts.
//!
//! Parallel to prepared static grids and prepared navmeshes: a builder snapshots
//! a grid into an abstract structure; the prepared map answers
//! [`SearchRequest`]s without re-reading a mutable grid. Concrete consumer:
//! [`crate::HPAStarBuilder`].

use crate::{
    grid::Grid,
    point::Point,
    search::{SearchRequest, SearchResult},
};

/// Preprocesses a static grid into a hierarchical search structure.
pub trait HierarchicalGridBuilder {
    type Map: PreparedHierarchicalGrid;

    fn name(&self) -> &'static str;

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, HierarchicalGridBuildError>;
}

/// Immutable hierarchical map that answers point-to-point grid searches.
pub trait PreparedHierarchicalGrid {
    fn name(&self) -> &'static str;

    fn search(&self, request: SearchRequest) -> SearchResult;
}

/// Hierarchical preprocess failed (cluster size or non-uniform costs).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum HierarchicalGridBuildError {
    #[error("HPA* cluster size must be greater than zero")]
    InvalidClusterSize,
    #[error("HPA* supports only uniform-cost grids; cell {point:?} has traversal cost {cost}")]
    NonUniformCost { point: Point, cost: usize },
}
