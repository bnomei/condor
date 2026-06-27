//! Continuous polygon path types and [`PolygonPathfinder`] trait.

use crate::polygonal::{Point2, PolygonScene, PolygonSearchRequest};
use std::{error::Error, fmt};

/// Error returned when polygon path construction violates invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolygonPathBuildError {
    message: &'static str,
}

impl PolygonPathBuildError {
    const fn new(message: &'static str) -> Self {
        Self { message }
    }

    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }
}

impl fmt::Display for PolygonPathBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for PolygonPathBuildError {}

/// Non-empty polyline in scene coordinates with Euclidean traversal cost.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonPath {
    points: Vec<Point2>,
    cost: f64,
}

impl PolygonPath {
    pub fn from_points(points: Vec<Point2>) -> Result<Self, PolygonPathBuildError> {
        if points.is_empty() {
            return Err(PolygonPathBuildError::new(
                "polygon paths must contain at least one point",
            ));
        }
        let cost = points
            .windows(2)
            .map(|pair| pair[0].distance_to(pair[1]))
            .sum();
        Ok(Self { points, cost })
    }

    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, PolygonPathBuildError> {
        if points.is_empty() {
            return Err(PolygonPathBuildError::new(
                "polygon paths must contain at least one point",
            ));
        }
        Ok(Self { points, cost })
    }

    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points
            .first()
            .copied()
            .expect("polygon paths must contain at least one point")
    }

    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points
            .last()
            .copied()
            .expect("polygon paths must contain at least one point")
    }

    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Counters and cost summary produced by a polygon search.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PolygonSearchStats {
    pub visited_nodes: usize,
    pub path_cost: Option<f64>,
}

/// Outcome of a polygon scene search, including an optional [`PolygonPath`].
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonSearchResult {
    pub path: Option<PolygonPath>,
    pub stats: PolygonSearchStats,
}

impl PolygonSearchResult {
    #[must_use]
    pub fn found(path: PolygonPath, visited_nodes: usize) -> Self {
        let path_cost = path.cost();
        Self {
            path: Some(path),
            stats: PolygonSearchStats {
                visited_nodes,
                path_cost: Some(path_cost),
            },
        }
    }

    #[must_use]
    pub const fn not_found(visited_nodes: usize) -> Self {
        Self {
            path: None,
            stats: PolygonSearchStats {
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

/// Polygon scene pathfinding algorithm entrypoint.
pub trait PolygonPathfinder {
    fn name(&self) -> &'static str;

    fn search(&self, scene: &PolygonScene, request: PolygonSearchRequest) -> PolygonSearchResult;
}

#[cfg(test)]
mod tests {
    use super::PolygonPath;
    use crate::polygonal::Point2;

    #[test]
    fn polygon_path_computes_euclidean_cost_from_points() {
        let path = PolygonPath::from_points(vec![
            Point2::new(1.0, 1.0),
            Point2::new(4.0, 5.0),
            Point2::new(7.0, 5.0),
        ])
        .expect("polygon path contains at least one point");

        assert_eq!(path.start(), Point2::new(1.0, 1.0));
        assert_eq!(path.goal(), Point2::new(7.0, 5.0));
        assert!((path.cost() - 8.0).abs() <= 1e-9);
        assert_eq!(path.len(), 3);
        assert!(!path.is_empty());
    }
}
