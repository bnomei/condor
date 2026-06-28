//! Shared request, result, and [`Pathfinder`] trait for grid search.

use crate::{grid::Grid, path::Path, point::Point};

/// Start and goal endpoints for a single grid search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchRequest {
    pub start: Point,
    pub goal: Point,
}

impl SearchRequest {
    #[must_use]
    pub const fn new(start: Point, goal: Point) -> Self {
        Self { start, goal }
    }
}

/// Counters and cost summary produced by a grid search.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchStats {
    pub visited_nodes: usize,
    pub path_cost: Option<usize>,
}

/// Outcome of a grid search, including an optional [`Path`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub path: Option<Path>,
    pub stats: SearchStats,
}

impl SearchResult {
    #[must_use]
    pub fn found(path: Path, visited_nodes: usize) -> Self {
        let path_cost = path.cost();
        Self {
            path: Some(path),
            stats: SearchStats {
                visited_nodes,
                path_cost: Some(path_cost),
            },
        }
    }

    #[must_use]
    pub const fn not_found(visited_nodes: usize) -> Self {
        Self {
            path: None,
            stats: SearchStats {
                visited_nodes,
                path_cost: None,
            },
        }
    }

    #[must_use]
    pub fn is_found(&self) -> bool {
        self.path.is_some()
    }
}

/// Grid pathfinding algorithm entrypoint.
pub trait Pathfinder {
    fn name(&self) -> &'static str;

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult;
}
