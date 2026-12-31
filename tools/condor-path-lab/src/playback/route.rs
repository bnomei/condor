//! Coordinate conversion and outcome labels for the playback canvas.

/// Display classification shared by solver and preview outcomes.
///
/// A successful preview can report a count or assignment without a playable route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RouteQuality {
    /// Successful solver route or preview decision.
    Found,
    /// Partial path or incomplete batch.
    Partial,
    /// Secondary/fallback route after primary failure.
    Fallback,
    /// No route or feasible preview result.
    NoPath,
    /// Agent error or refused preview.
    Error,
}

impl RouteQuality {
    /// Display label for the Agent's outcome.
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

/// One returned waypoint with its playback turn and coordinate space.
/// [`Self::Grid`] uses integer IntGrid cells. Consecutive turns on the same
/// cell represent a wait.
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
    /// Polygon or navmesh waypoint in level pixels.
    ///
    /// Use [`Self::as_grid_cell_in_layer`] to account for the layer offset
    /// and grid size before drawing on the IntGrid canvas.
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

    /// Returns a cell index without checking the surface bounds.
    ///
    /// Planar coordinates round down and negative values saturate to zero.
    /// `LevelPixel` returns `None`; use [`Self::as_grid_cell_in_layer`] instead.
    pub fn as_grid_cell(self) -> Option<(usize, usize)> {
        match self {
            Self::Grid { x, y, .. } => Some((x, y)),
            Self::Planar { x, y, .. } => Some((x.floor() as usize, y.floor() as usize)),
            Self::LevelPixel { .. } => None,
        }
    }

    /// Maps a waypoint to canvas cells using a positive grid size.
    ///
    /// Subtracts the layer's `__pxTotalOffsetX/Y` from pixel coordinates before
    /// dividing by `__gridSize`. Negative results return `None`. Cell-space
    /// points use [`Self::as_grid_cell`]. Neither conversion checks upper bounds.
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
