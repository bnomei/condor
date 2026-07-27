//! Route point and quality tags for returned-route playback.
//!
//! [`RoutePoint`] carries coordinate-space tags (grid cell, planar cell, level
//! pixel) so the canvas can rasterize discrete and continuous solvers without
//! guessing units. [`RouteQuality`] mirrors solver outcome variants for styling.

/// Outcome tag for one Agent's returned route on the playback canvas.
///
/// Mirrors solver `AgentOutcome` variants so the timeline can hold partial,
/// fallback, empty, and error agents without inventing synthetic waypoints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RouteQuality {
    /// Full successful route; canvas may hold at goal past the last sample.
    Found,
    /// Incomplete route returned by an incremental/fallback surface.
    Partial,
    /// Secondary/fallback route after primary failure.
    Fallback,
    /// Search completed with no route.
    NoPath,
    /// Solver or projection error for this agent.
    Error,
}

impl RouteQuality {
    /// Stable UI label for status chrome and agent legends.
    pub fn label(self) -> &'static str {
        match self {
            Self::Found => "Found",
            Self::Partial => "Partial",
            Self::Fallback => "Fallback",
            Self::NoPath => "NoPath",
            Self::Error => "Error",
        }
    }
}

/// One sample on a returned route, tagged with its coordinate space.
///
/// - [`Grid`](Self::Grid): integer IntGrid cells from discrete solvers.
/// - [`Planar`](Self::Planar): continuous positions already in cell units.
/// - [`LevelPixel`](Self::LevelPixel): level pixel space (polygon/navmesh);
///   convert via layer offset and grid size before rastering onto the IntGrid canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoutePoint {
    Grid {
        turn: usize,
        x: usize,
        y: usize,
    },
    /// Continuous point in IntGrid cell coordinates (fractional allowed).
    Planar {
        turn: usize,
        x: f64,
        y: f64,
    },
    /// Continuous point in level pixel coordinates.
    ///
    /// Polygon and navmesh adapters operate in this space. Convert through the
    /// active layer offset and grid size before rastering onto the IntGrid canvas.
    LevelPixel {
        turn: usize,
        x: f64,
        y: f64,
    },
}

impl RoutePoint {
    /// Integer grid sample at `turn` (cell coordinates).
    pub fn grid(turn: usize, x: usize, y: usize) -> Self {
        Self::Grid { turn, x, y }
    }

    /// Continuous cell-space sample at `turn`.
    pub fn planar(turn: usize, x: f64, y: f64) -> Self {
        Self::Planar { turn, x, y }
    }

    /// Level-pixel sample at `turn`; requires layer conversion to canvas cells.
    pub fn level_pixel(turn: usize, x: f64, y: f64) -> Self {
        Self::LevelPixel { turn, x, y }
    }

    /// Playback turn index for this sample (MAPF / multi-step clock).
    pub fn turn(self) -> usize {
        match self {
            Self::Grid { turn, .. } | Self::Planar { turn, .. } | Self::LevelPixel { turn, .. } => {
                turn
            }
        }
    }

    /// Floor to an IntGrid cell when the point is already in cell space.
    ///
    /// Returns `None` for [`LevelPixel`] so callers cannot silently treat
    /// pixels as cells; use [`as_grid_cell_in_layer`](Self::as_grid_cell_in_layer).
    pub fn as_grid_cell(self) -> Option<(usize, usize)> {
        match self {
            Self::Grid { x, y, .. } => Some((x, y)),
            Self::Planar { x, y, .. } => Some((x.floor() as usize, y.floor() as usize)),
            // Pixel-space routes require the active layer conversion.  Returning
            // `None` is preferable to silently drawing pixels as grid cells.
            Self::LevelPixel { .. } => None,
        }
    }

    /// Rasterizes any coordinate space onto IntGrid cells using the active layer.
    ///
    /// `layer_offset` is LDtk `__pxTotalOffsetX/Y`; `grid_size` is `__gridSize`.
    /// Level-pixel points subtract the offset and divide by cell size. Non-pixel
    /// variants fall back to [`as_grid_cell`](Self::as_grid_cell).
    pub fn as_grid_cell_in_layer(
        self,
        grid_size: i64,
        layer_offset: (i64, i64),
    ) -> Option<(usize, usize)> {
        if grid_size <= 0 {
            return None;
        }
        match self {
            Self::LevelPixel { x, y, .. } => {
                let x = ((x - layer_offset.0 as f64) / grid_size as f64).floor();
                let y = ((y - layer_offset.1 as f64) / grid_size as f64).floor();
                (x >= 0.0 && y >= 0.0).then_some((x as usize, y as usize))
            }
            _ => self.as_grid_cell(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RoutePoint;

    #[test]
    fn level_pixel_points_require_layer_conversion() {
        let point = RoutePoint::level_pixel(0, 48.0, 80.0);
        assert_eq!(point.as_grid_cell(), None);
        assert_eq!(point.as_grid_cell_in_layer(16, (16, 32)), Some((2, 3)));
    }
}
