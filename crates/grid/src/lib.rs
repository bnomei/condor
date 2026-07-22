//! Grid-domain substrate for discrete pathfinding.
//!
//! The public facade re-exports these types for compatibility while this crate
//! owns their implementation.

#![forbid(unsafe_code)]

pub mod grid;
pub mod path;
pub mod point;
pub mod search;

pub use grid::{Cell, Grid, GridBuildError, GridBuilder, GridEditError, GridStorage};
pub use path::{Path, PathBuildError};
pub use point::Point;
pub use search::{
    GridSearchError, Pathfinder, SearchOutcome, SearchPathCost, SearchRequest, SearchResult,
    SearchStats, SearchVisitStats,
};
