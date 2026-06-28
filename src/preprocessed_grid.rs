//! Neutral static-grid preprocess/query contracts.
//!
//! This module defines a build-once/query-many lane for static grid search.
//! The starter implementation is deliberately a pass-through baseline: it owns
//! an immutable grid snapshot, records build metadata, and delegates queries to
//! the existing online A* implementation.

use std::{error::Error, fmt};

use crate::{
    AStar, Grid, Pathfinder, Point,
    search::{SearchRequest, SearchResult},
};

/// Preprocesses a static grid into a queryable prepared map.
pub trait PreprocessedGridBuilder {
    type Map: PreparedGridSearch;

    fn name(&self) -> &'static str;

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError>;
}

/// Prepared static grid that answers repeated point-to-point search requests.
pub trait PreparedGridSearch {
    fn name(&self) -> &'static str;

    fn grid(&self) -> &Grid;

    fn metadata(&self) -> &PreprocessedGridMetadata;

    fn search(&self, request: SearchRequest) -> SearchResult;
}

/// Build-time summary of grid shape, walkability, and movement model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreprocessedGridMetadata {
    pub builder_name: &'static str,
    pub query_algorithm: &'static str,
    pub width: usize,
    pub height: usize,
    pub cell_count: usize,
    pub walkable_cell_count: usize,
    pub blocked_cell_count: usize,
    pub movement_model: &'static str,
    pub cost_model: &'static str,
}

/// Error returned when static grid preprocessing fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreprocessedGridBuildError {
    message: String,
}

impl PreprocessedGridBuildError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PreprocessedGridBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl Error for PreprocessedGridBuildError {}

impl From<Box<dyn Error>> for PreprocessedGridBuildError {
    fn from(error: Box<dyn Error>) -> Self {
        Self::new(error.to_string())
    }
}

/// Pass-through builder that clones the grid and delegates queries to [`AStar`].
#[derive(Debug, Clone, Copy, Default)]
pub struct StaticPreparedGridBuilder;

impl StaticPreparedGridBuilder {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreprocessedGridBuilder for StaticPreparedGridBuilder {
    type Map = StaticPreparedGrid;

    fn name(&self) -> &'static str {
        "static-prepared-grid"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        Ok(StaticPreparedGrid {
            grid: grid.clone(),
            metadata: metadata_for_grid(grid, self.name(), AStar.name()),
        })
    }
}

/// Immutable grid snapshot with metadata for repeated online search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticPreparedGrid {
    grid: Grid,
    metadata: PreprocessedGridMetadata,
}

impl StaticPreparedGrid {
    #[must_use]
    pub fn builder() -> StaticPreparedGridBuilder {
        StaticPreparedGridBuilder
    }
}

impl PreparedGridSearch for StaticPreparedGrid {
    fn name(&self) -> &'static str {
        self.metadata.builder_name
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        AStar.search(&self.grid, request)
    }
}

pub(crate) fn metadata_for_grid(
    grid: &Grid,
    builder_name: &'static str,
    query_algorithm: &'static str,
) -> PreprocessedGridMetadata {
    let mut walkable_cell_count = 0usize;
    let mut weighted = false;

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(point) {
                walkable_cell_count += 1;
                weighted |= cost != 1;
            }
        }
    }

    let cell_count = grid.cell_count();
    PreprocessedGridMetadata {
        builder_name,
        query_algorithm,
        width: grid.width(),
        height: grid.height(),
        cell_count,
        walkable_cell_count,
        blocked_cell_count: cell_count - walkable_cell_count,
        movement_model: "4-way",
        cost_model: if weighted { "weighted" } else { "uniform" },
    }
}
