//! Route point and quality tags for returned-route playback.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RouteQuality {
    Found,
    Partial,
    Fallback,
    NoPath,
    Error,
}

impl RouteQuality {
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoutePoint {
    Grid {
        turn: usize,
        x: usize,
        y: usize,
    },
    /// A continuous point expressed in IntGrid cell coordinates.
    Planar {
        turn: usize,
        x: f64,
        y: f64,
    },
    /// A continuous point expressed in level pixel coordinates.
    ///
    /// Polygon and navmesh adapters operate in this coordinate space.  It must
    /// be converted through the active layer offset/grid size before rastering
    /// onto the IntGrid canvas.
    LevelPixel {
        turn: usize,
        x: f64,
        y: f64,
    },
}

impl RoutePoint {
    pub fn grid(turn: usize, x: usize, y: usize) -> Self {
        Self::Grid { turn, x, y }
    }

    pub fn planar(turn: usize, x: f64, y: f64) -> Self {
        Self::Planar { turn, x, y }
    }

    pub fn level_pixel(turn: usize, x: f64, y: f64) -> Self {
        Self::LevelPixel { turn, x, y }
    }

    pub fn turn(self) -> usize {
        match self {
            Self::Grid { turn, .. } | Self::Planar { turn, .. } | Self::LevelPixel { turn, .. } => {
                turn
            }
        }
    }

    pub fn as_grid_cell(self) -> Option<(usize, usize)> {
        match self {
            Self::Grid { x, y, .. } => Some((x, y)),
            Self::Planar { x, y, .. } => Some((x.floor() as usize, y.floor() as usize)),
            // Pixel-space routes require the active layer conversion.  Returning
            // `None` is preferable to silently drawing pixels as grid cells.
            Self::LevelPixel { .. } => None,
        }
    }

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
