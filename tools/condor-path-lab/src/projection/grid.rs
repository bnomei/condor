//! Projects IntGrid terrain into blocked cells and traversal costs.
//! Height bands affect terrain editing but are not part of the solver grid.

use condor_grid::{Cell, Grid, GridBuilder, Point};

use crate::document::{ActiveSurface, TerrainKind};

use super::ProjectionError;

/// Grid and cost classification used by solver compatibility checks.
#[derive(Debug, Clone)]
pub struct GridProjection {
    /// Condor grid with walkability and per-cell costs.
    pub grid: Grid,
    /// Column count of the IntGrid layer.
    pub width: usize,
    /// Row count of the IntGrid layer.
    pub height: usize,
    /// True when every walkable cell has cost 1. Blocked cells do not count.
    pub unit_cost_only: bool,
}

/// Builds a [`GridProjection`] from the active IntGrid layer and terrain mapping.
///
/// Requires an authored layer, one row-major CSV value per cell, and a terrain
/// mapping for each value. Open cells default to unit cost in `GridBuilder`.
pub fn project_grid(surface: &ActiveSurface) -> Result<GridProjection, ProjectionError> {
    if !surface.has_authored_int_grid {
        return Err(ProjectionError::MissingData(
            "level has no authored IntGrid layer".into(),
        ));
    }
    surface
        .mapping_complete()
        .map_err(ProjectionError::MissingData)?;
    let width = surface.grid_width as usize;
    let height = surface.grid_height as usize;
    if width == 0 || height == 0 {
        return Err(ProjectionError::Invalid(
            "IntGrid layer has zero dimensions".into(),
        ));
    }
    let expected = width.saturating_mul(height);
    if surface.int_grid_csv.len() != expected {
        return Err(ProjectionError::Invalid(format!(
            "intGridCsv length {} != {width}×{height}",
            surface.int_grid_csv.len()
        )));
    }

    let mut blocked = Vec::new();
    let mut costs = Vec::new();
    let mut unit_cost_only = true;

    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let value = surface.int_grid_csv[index];
            let kind = surface.terrain(value).ok_or_else(|| {
                ProjectionError::MissingData(format!("unmapped IntGrid value {value}"))
            })?;
            match kind {
                TerrainKind::Blocked => blocked.push(Point::new(x, y)),
                TerrainKind::Walkable { cost, .. } => {
                    if cost != 1 {
                        unit_cost_only = false;
                    }
                    if cost != 1 {
                        costs.push((Point::new(x, y), cost as usize));
                    }
                }
            }
        }
    }

    let mut builder = GridBuilder::new(width, height).blocked(blocked);
    if !costs.is_empty() {
        builder = builder.costs(costs);
    }
    let grid = builder
        .build()
        .map_err(|err| ProjectionError::Invalid(err.to_string()))?;

    let _ = Cell::Open;

    Ok(GridProjection {
        grid,
        width,
        height,
        unit_cost_only,
    })
}
