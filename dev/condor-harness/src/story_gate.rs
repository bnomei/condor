//! Thresholds for comparing queries within a story family.
//!
//! Each story test chooses its own predicate, such as a reduction in node
//! expansions or a difference in path cost. [`assert_fraction_gate`] checks
//! how often that predicate holds, not the average size of the difference.

#![allow(dead_code)]

/// Minimum fraction of scenarios that must satisfy the story predicate.
pub const MIN_FRACTION: f64 = 0.5;

/// Inclusive threshold for relative differences and reductions.
pub const MIN_RELATIVE: f64 = 0.15;

/// Relative expansion reduction `(baseline - primary) / baseline`.
/// A zero counter is treated as a baseline of one in both terms.
#[must_use]
pub fn expansion_reduction(primary_visited: usize, counter_visited: usize) -> f64 {
    let counter = counter_visited.max(1) as f64;
    (counter - primary_visited as f64) / counter
}

/// Whether [`expansion_reduction`] reaches [`MIN_RELATIVE`].
#[must_use]
pub fn primary_expands_less(primary_visited: usize, counter_visited: usize) -> bool {
    expansion_reduction(primary_visited, counter_visited) >= MIN_RELATIVE
}

/// Tests `|a - b| / max(a, b, 1)` against [`MIN_RELATIVE`] in either direction.
#[must_use]
pub fn expansions_differ(a: usize, b: usize) -> bool {
    let larger = a.max(b).max(1) as f64;
    (a as f64 - b as f64).abs() / larger >= MIN_RELATIVE
}

/// Fraction of items for which `predicate` holds, or zero for an empty slice.
#[must_use]
pub fn fraction_meeting<T, F>(items: &[T], mut predicate: F) -> f64
where
    F: FnMut(&T) -> bool,
{
    if items.is_empty() {
        return 0.0;
    }
    let mut wins = 0usize;
    for item in items {
        if predicate(item) {
            wins += 1;
        }
    }
    wins as f64 / items.len() as f64
}

/// Checks the fraction of scenarios satisfying `predicate` for one family.
///
/// # Panics
///
/// Panics for an empty slice or a fraction below [`MIN_FRACTION`], reporting
/// the family label and the number of matching scenarios out of the total.
pub fn assert_fraction_gate<T, F>(family: &str, items: &[T], mut predicate: F, detail: &str)
where
    F: FnMut(&T) -> bool,
{
    let mut wins = 0usize;
    for item in items {
        if predicate(item) {
            wins += 1;
        }
    }
    let total = items.len();
    let ratio = if total == 0 {
        0.0
    } else {
        wins as f64 / total as f64
    };
    assert!(
        ratio >= MIN_FRACTION,
        "{family} discrimination gate failed: {wins}/{total} ({ratio:.2}) < {MIN_FRACTION} ({detail})"
    );
}

/// Median of the sample, averaging the two central values for even lengths.
///
/// # Panics
///
/// Panics if `values` is empty.
#[must_use]
pub fn median_f64(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "median_f64 requires a non-empty slice");
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    if n.is_multiple_of(2) {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    } else {
        sorted[n / 2]
    }
}

/// Counts non-walkable cells in `0..width` by `0..height`, including any
/// positions outside the grid.
#[must_use]
pub fn count_blocked(grid: &condor_grid::Grid, width: usize, height: usize) -> usize {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| !grid.is_walkable(condor_grid::Point::new(x, y)))
        .count()
}
