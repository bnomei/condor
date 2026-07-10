//! Shared synthetic grid layout helpers (story packs + flow field).

use std::error::Error;

use crate::{
    grid::{Cell, Grid},
    point::Point,
};

/// Vertical warehouse shelves with periodic cross-aisle openings.
pub(crate) fn apply_warehouse_aisles(
    grid: &mut Grid,
    aisle_spacing: usize,
    cross_aisle_spacing: usize,
) -> Result<(), Box<dyn Error>> {
    if aisle_spacing == 0 || cross_aisle_spacing == 0 {
        return Err("warehouse aisle spacings must be non-zero".into());
    }
    let width = grid.width();
    let height = grid.height();
    for shelf_x in (aisle_spacing..width.saturating_sub(1)).step_by(aisle_spacing) {
        for y in 0..height {
            if y % cross_aisle_spacing == 0 || y + 1 == height {
                continue;
            }
            if !grid.set_cell(Point::new(shelf_x, y), Cell::Blocked) {
                return Err(format!("failed to block warehouse shelf at ({shelf_x},{y})").into());
            }
        }
    }
    Ok(())
}

/// Vertical partitions with alternating door gaps (story-grid rooms semantics).
pub(crate) fn apply_rooms_and_corridors(
    grid: &mut Grid,
    partition_spacing: usize,
    gap_width: usize,
) -> Result<(), Box<dyn Error>> {
    if partition_spacing == 0 {
        return Err("partition_spacing must be non-zero".into());
    }
    let width = grid.width();
    let height = grid.height();
    for wall_x in (partition_spacing..width.saturating_sub(1)).step_by(partition_spacing) {
        let wall_index = wall_x / partition_spacing;
        let gap_start = if wall_index.is_multiple_of(2) {
            partition_spacing / 2
        } else {
            height.saturating_sub((partition_spacing / 2) + gap_width)
        };

        for y in 0..height {
            if (gap_start..gap_start + gap_width).contains(&y) {
                continue;
            }
            if !grid.set_cell(Point::new(wall_x, y), Cell::Blocked) {
                return Err(format!("failed to block room wall at ({wall_x},{y})").into());
            }
        }
    }
    Ok(())
}
