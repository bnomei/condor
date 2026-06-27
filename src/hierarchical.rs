//! Build-once hierarchical grid preprocess and query contracts.

use std::error::Error;
use std::fmt;

use crate::{
    grid::Grid,
    search::{SearchRequest, SearchResult},
};

/// Preprocesses a grid into a hierarchical search structure.
pub trait HierarchicalGridBuilder {
    type Map: PreparedHierarchicalGrid;

    fn name(&self) -> &'static str;

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, HierarchicalGridBuildError>;
}

/// Prepared hierarchical grid that answers point-to-point search requests.
pub trait PreparedHierarchicalGrid {
    fn name(&self) -> &'static str;

    fn search(&self, request: SearchRequest) -> SearchResult;
}

/// Error returned when hierarchical grid preprocessing fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HierarchicalGridBuildError {
    message: String,
}

impl HierarchicalGridBuildError {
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

impl fmt::Display for HierarchicalGridBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl Error for HierarchicalGridBuildError {}

impl From<Box<dyn Error>> for HierarchicalGridBuildError {
    fn from(error: Box<dyn Error>) -> Self {
        Self::new(error.to_string())
    }
}
