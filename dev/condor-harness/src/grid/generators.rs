//! Deterministic obstacle layouts for grid, flow-field, and any-angle fixtures.
//!
//! Generators block cells in place. Gaps leave existing cells unchanged, so
//! applying a generator after a literal layout never reopens a blocked cell.

use crate::{ArtifactContractLocation, CorpusError as ArtifactDataError};
use condor_grid::{Cell, Grid, Point};

/// One `xorshift64*` step. Seeds zero and one produce the same sequence.
#[must_use]
pub fn xorshift64(seed: u64) -> u64 {
    let mut state = seed.max(1);
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    state.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// Blocks the inclusive span `start_x..=end_x` clipped to the grid width.
/// A reversed span or an out-of-bounds row is an error.
pub fn apply_horizontal_wall(
    grid: &mut Grid,
    row: usize,
    start_x: usize,
    end_x: usize,
) -> Result<(), ArtifactDataError> {
    if start_x > end_x {
        return Err(ArtifactDataError::invalid_value(
            "horizontal-wall generator",
            "start_x/end_x",
            ArtifactContractLocation::NONE,
            format!("{start_x}/{end_x}"),
        ));
    }
    if row >= grid.height() {
        return Err(ArtifactDataError::invalid_value(
            "horizontal-wall generator",
            "row",
            ArtifactContractLocation::NONE,
            row,
        ));
    }
    for x in start_x..=end_x.min(grid.width().saturating_sub(1)) {
        grid.set_cell(Point::new(x, row), Cell::Blocked)?;
    }
    Ok(())
}

/// Blocks each in-bounds wall row, leaving a gap in every other spacing interval.
/// Gates align across rows. Both spacing and width must be positive.
pub fn apply_alternating_gates(
    grid: &mut Grid,
    wall_rows: &[usize],
    gate_spacing: usize,
    gate_width: usize,
) -> Result<(), ArtifactDataError> {
    if gate_spacing == 0 || gate_width == 0 {
        return Err(ArtifactDataError::invalid_value(
            "alternating-gates generator",
            "gate_spacing/gate_width",
            ArtifactContractLocation::NONE,
            format!("{gate_spacing}/{gate_width}"),
        ));
    }
    let width = grid.width();
    for &row in wall_rows {
        if row >= grid.height() {
            continue;
        }
        for x in 0..width {
            let in_gate = (x / gate_spacing).is_multiple_of(2)
                && x % gate_spacing < gate_width.min(gate_spacing);
            if !in_gate {
                grid.set_cell(Point::new(x, row), Cell::Blocked)?;
            }
        }
    }
    Ok(())
}

/// Places up to `length` blocked squares of side `thickness` along a staircase.
/// Steps, thickness, and length must be positive. Squares clip to the grid.
pub fn apply_staircase_ribbon(
    grid: &mut Grid,
    start_x: usize,
    start_y: usize,
    step_x: usize,
    step_y: usize,
    thickness: usize,
    length: usize,
) -> Result<(), ArtifactDataError> {
    if step_x == 0 || step_y == 0 || thickness == 0 || length == 0 {
        return Err(ArtifactDataError::invalid_value(
            "staircase-ribbon generator",
            "step/thickness/length",
            ArtifactContractLocation::NONE,
            format!("{step_x}/{step_y}/{thickness}/{length}"),
        ));
    }
    let width = grid.width();
    let height = grid.height();
    let mut x = start_x;
    let mut y = start_y;
    for _ in 0..length {
        for dx in 0..thickness {
            for dy in 0..thickness {
                let cx = x.saturating_add(dx);
                let cy = y.saturating_add(dy);
                if cx < width && cy < height {
                    grid.set_cell(Point::new(cx, cy), Cell::Blocked)?;
                }
            }
        }
        x = x.saturating_add(step_x);
        y = y.saturating_add(step_y);
        if x >= width || y >= height {
            break;
        }
    }
    Ok(())
}

/// Blocks cells where `x + y` is even, including the origin.
pub fn apply_checkerboard(grid: &mut Grid) -> Result<(), ArtifactDataError> {
    let width = grid.width();
    let height = grid.height();
    for y in 0..height {
        for x in 0..width {
            if (x + y).is_multiple_of(2) {
                grid.set_cell(Point::new(x, y), Cell::Blocked)?;
            }
        }
    }
    Ok(())
}

/// Scatters obstacles in row-major order using a seeded per-cell threshold.
/// `density_percent` must be in `0..=100`; it is not an exact blocked-cell count.
pub fn apply_salt_and_pepper(
    grid: &mut Grid,
    seed: u64,
    density_percent: u8,
) -> Result<(), ArtifactDataError> {
    if density_percent > 100 {
        return Err(ArtifactDataError::invalid_value(
            "salt-and-pepper generator",
            "density_percent",
            ArtifactContractLocation::NONE,
            density_percent,
        ));
    }
    let width = grid.width();
    let height = grid.height();
    let mut state = seed.max(1);
    for y in 0..height {
        for x in 0..width {
            state = xorshift64(state);
            if (state % 100) < u64::from(density_percent) {
                grid.set_cell(Point::new(x, y), Cell::Blocked)?;
            }
        }
    }
    Ok(())
}

/// Vertical warehouse shelves with periodic cross-aisle openings.
pub fn apply_warehouse_aisles(
    grid: &mut Grid,
    aisle_spacing: usize,
    cross_aisle_spacing: usize,
) -> Result<(), ArtifactDataError> {
    if aisle_spacing == 0 || cross_aisle_spacing == 0 {
        return Err(ArtifactDataError::invalid_value(
            "warehouse aisle generator",
            "aisle_spacing/cross_aisle_spacing",
            ArtifactContractLocation::NONE,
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

/// Adds vertical partitions with door gaps alternating between bottom and top.
/// A zero gap closes each partition; the partition spacing must be positive.
pub fn apply_rooms_and_corridors(
    grid: &mut Grid,
    partition_spacing: usize,
    gap_width: usize,
) -> Result<(), ArtifactDataError> {
    if partition_spacing == 0 {
        return Err(ArtifactDataError::invalid_value(
            "rooms-and-corridors generator",
            "partition_spacing",
            ArtifactContractLocation::NONE,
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
