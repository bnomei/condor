//! Shared synthetic grid layout helpers for story packs and flow-field fixtures.
//!
//! Mutates an existing open [`Grid`] in place: warehouse aisles and room/corridor
//! partitions used by deterministic generators, not public map formats.

use crate::{
    ArtifactDataError,
    grid::{Cell, Grid},
    point::Point,
};

/// Vertical warehouse shelves with periodic cross-aisle openings.
pub(crate) fn apply_warehouse_aisles(
    grid: &mut Grid,
    aisle_spacing: usize,
    cross_aisle_spacing: usize,
) -> Result<(), ArtifactDataError> {
    if aisle_spacing == 0 || cross_aisle_spacing == 0 {
        return Err(ArtifactDataError::invalid_value(
            "warehouse aisle generator",
            "aisle_spacing/cross_aisle_spacing",
            crate::ArtifactContractLocation::NONE,
            format!("{aisle_spacing}/{cross_aisle_spacing}"),
        ));
    }
    let width = grid.width();
    let height = grid.height();
    for shelf_x in (aisle_spacing..width.saturating_sub(1)).step_by(aisle_spacing) {
        for y in 0..height {
            if y % cross_aisle_spacing == 0 || y + 1 == height {
                continue;
            }
            grid.set_cell(Point::new(shelf_x, y), Cell::Blocked)?;
        }
    }
    Ok(())
}

/// Vertical partitions with alternating door gaps (story-grid rooms semantics).
pub(crate) fn apply_rooms_and_corridors(
    grid: &mut Grid,
    partition_spacing: usize,
    gap_width: usize,
) -> Result<(), ArtifactDataError> {
    if partition_spacing == 0 {
        return Err(ArtifactDataError::invalid_value(
            "rooms-and-corridors generator",
            "partition_spacing",
            crate::ArtifactContractLocation::NONE,
            partition_spacing,
        ));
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
            grid.set_cell(Point::new(wall_x, y), Cell::Blocked)?;
        }
    }
    Ok(())
}
