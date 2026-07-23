//! Shared discrimination helpers for story-lab multi-query families.
//!
//! A family passes when, on at least [`MIN_FRACTION`] of scenarios, its
//! comparison pair differs by at least [`MIN_RELATIVE`] on the success metric
//! (typically `visited_nodes`). Used by story integration tests — not by capture
//! report writers. Thresholds are deliberate product gates; change them only with
//! story-family catalog alignment.

#![allow(dead_code)]

/// Minimum fraction of scenarios that must meet the relative threshold.
pub const MIN_FRACTION: f64 = 0.5;

/// Minimum relative difference |a − b| / max(a, b, 1) for a "win".
pub const MIN_RELATIVE: f64 = 0.15;

/// Relative expansion reduction: `(counter − primary) / max(counter, 1)`.
/// Positive when `primary` expands less than `counter`.
#[must_use]
pub fn expansion_reduction(primary_visited: usize, counter_visited: usize) -> f64 {
    let counter = counter_visited.max(1) as f64;
    (counter - primary_visited as f64) / counter
}

/// True when primary expands at least [`MIN_RELATIVE`] less than counter.
#[must_use]
pub fn primary_expands_less(primary_visited: usize, counter_visited: usize) -> bool {
    expansion_reduction(primary_visited, counter_visited) >= MIN_RELATIVE
}

/// True when the two visited counts differ by at least [`MIN_RELATIVE`]
/// relative to the larger count.
#[must_use]
pub fn expansions_differ(a: usize, b: usize) -> bool {
    let larger = a.max(b).max(1) as f64;
    (a as f64 - b as f64).abs() / larger >= MIN_RELATIVE
}

/// Fraction of items for which `predicate` holds.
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

/// Assert ≥ [`MIN_FRACTION`] of scenarios satisfy `predicate`.
///
/// On failure, reports wins/total and the family label.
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

/// Median of a non-empty `f64` slice (sorts a copy).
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

/// Count blocked (non-walkable) cells in a rectangular grid slice.
#[must_use]
pub fn count_blocked(grid: &condor_grid::Grid, width: usize, height: usize) -> usize {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| !grid.is_walkable(condor_grid::Point::new(x, y)))
        .count()
}
