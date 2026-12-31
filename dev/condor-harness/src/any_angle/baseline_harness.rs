//! Compares any-angle solver results with the visibility graph over all grid vertices.
//!
//! The harness checks reachability, segment legality, and cost, not which
//! equal-cost path a solver returns. Public Anya search uses the same oracle;
//! its records do not measure the interval candidate exposed by `Anya::inspect`.

use condor_core::{Point2, SearchOutcome};
use condor_grid::any_angle::exact_oracle_v0::{
    AnyAngleVisibilityGraphOracle, approximately_equal, segment_is_legal,
};
use condor_grid::{
    AnyAnglePathfinder, AnyAngleSearchError, AnyAngleSearchRequest, AnyAngleSearchResult, Anya,
    Cell, Grid, LazyThetaStar, Point, ThetaStar,
};

use super::{
    AnyAngleBenchmarkPack, AnyAngleCorrectnessPack, load_any_angle_baseline_corpus_v2,
    load_any_angle_correctness_pack,
};

const V2_DIRECT_LOS_ORACLE_SMOKE_ID: &str = "aa-v2-direct-los-short-32";

/// How a baseline solver participates in correctness and timing evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaselineSolverRole {
    /// Theta* and Lazy Theta* search without consulting the reference solver.
    Standalone,
    /// Public Anya search delegates to the visibility graph oracle.
    OracleSupervised,
    /// The reference search itself, used for self-comparisons.
    Oracle,
}

/// Stable solver identifiers used in baseline reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaselineSolverId {
    ThetaStar,
    LazyThetaStar,
    AnyaCertified,
    VisibilityGraphOracle,
}

impl BaselineSolverId {
    /// Report key for this baseline solver (`theta-star`, `anya-certified`, …).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ThetaStar => "theta-star",
            Self::LazyThetaStar => "lazy-theta-star",
            Self::AnyaCertified => "anya-certified",
            Self::VisibilityGraphOracle => "visibility-graph-oracle",
        }
    }

    /// Exactness role: standalone candidate, oracle-supervised, or pure oracle.
    #[must_use]
    pub const fn role(self) -> BaselineSolverRole {
        match self {
            Self::ThetaStar | Self::LazyThetaStar => BaselineSolverRole::Standalone,
            Self::AnyaCertified => BaselineSolverRole::OracleSupervised,
            Self::VisibilityGraphOracle => BaselineSolverRole::Oracle,
        }
    }

    /// Meaning of `visited_nodes` for this solver in baseline reports.
    #[must_use]
    pub const fn visited_nodes_label(self) -> &'static str {
        match self {
            Self::ThetaStar | Self::LazyThetaStar => "non-stale vertex expansions",
            Self::AnyaCertified => "oracle settled nodes (public search is supervisor-certified)",
            Self::VisibilityGraphOracle => "visibility-graph settled nodes",
        }
    }

    /// Presentation label for [`Self::role`] in capture tables.
    #[must_use]
    pub const fn solver_role_label(self) -> &'static str {
        match self.role() {
            BaselineSolverRole::Standalone => "standalone",
            BaselineSolverRole::OracleSupervised => "oracle-supervised",
            BaselineSolverRole::Oracle => "oracle",
        }
    }
}

/// Named corpus slice evaluated by the harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaselineCorpusId {
    CorrectnessPackV0,
    BaselineCorpusV2,
    Exhaustive3x3,
    Stratified4x4,
    SeededDifferential,
}

impl BaselineCorpusId {
    /// Stable corpus id string used in harness output and report joins.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CorrectnessPackV0 => "correctness-pack-v0",
            Self::BaselineCorpusV2 => "baseline-corpus-v2",
            Self::Exhaustive3x3 => "exhaustive-3x3",
            Self::Stratified4x4 => "stratified-4x4",
            Self::SeededDifferential => "seeded-differential",
        }
    }
}

/// One solver's result relative to the visibility graph oracle.
///
/// A solver error leaves reachability unknown and records zero visited nodes.
/// Only returned segments are checked for legality, so an absent path sets
/// `path_legal` to true.
#[derive(Debug, Clone, PartialEq)]
pub struct OracleComparisonRecord {
    pub corpus: BaselineCorpusId,
    pub scenario_label: String,
    pub solver: BaselineSolverId,
    pub oracle_found: bool,
    pub solver_found: bool,
    pub solver_error: Option<AnyAngleSearchError>,
    /// Only completed searches can agree with the oracle on reachability.
    pub reachability_match: bool,
    pub path_legal: bool,
    pub oracle_cost: Option<f64>,
    pub solver_cost: Option<f64>,
    /// Absolute cost difference when both searches found a path.
    pub absolute_cost_delta: Option<f64>,
    /// Absolute difference divided by oracle cost, omitted when the oracle
    /// cost is within `1e-12` of zero or either path is absent.
    pub relative_cost_delta: Option<f64>,
    pub path_point_count: Option<usize>,
    pub visited_nodes: usize,
    pub visited_nodes_label: &'static str,
    /// Both searches returned `NoPath`, or both paths have matching costs
    /// within tolerance and the solver's segments are legal.
    pub exact_match: bool,
    pub suboptimal: bool,
    /// The solver returned `NoPath` for a route the oracle found.
    pub false_no_path: bool,
    pub illegal_path: bool,
}

/// Aggregated exactness counters for one solver over a corpus run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BaselineExactnessSummary {
    pub queries_evaluated: usize,
    pub exact_matches: usize,
    pub exact_mismatches: usize,
    pub suboptimal_results: usize,
    /// Missed routes, including declared witnesses, also count in both mismatch totals.
    pub false_no_paths: usize,
    pub illegal_paths: usize,
    pub reachability_mismatches: usize,
}

impl BaselineExactnessSummary {
    /// Counts a reachability disagreement in both mismatch totals. When
    /// reachability agrees, suboptimal and illegal paths have separate counters
    /// and do not increment `exact_mismatches`.
    pub fn absorb(&mut self, record: &OracleComparisonRecord) {
        self.queries_evaluated += 1;
        if record.reachability_match {
            if record.exact_match {
                self.exact_matches += 1;
            } else if record.suboptimal {
                self.suboptimal_results += 1;
            } else if record.illegal_path {
                self.illegal_paths += 1;
            } else {
                self.exact_mismatches += 1;
            }
        } else {
            self.false_no_paths += usize::from(record.false_no_path);
            self.reachability_mismatches += 1;
            self.exact_mismatches += 1;
        }
    }
}

/// Per-query records in evaluation order, with one summary per corpus and solver.
#[derive(Debug, Clone, PartialEq)]
pub struct BaselineHarnessReport {
    pub records: Vec<OracleComparisonRecord>,
    /// Sorted by corpus name, then solver name.
    pub summaries: Vec<(BaselineCorpusId, BaselineSolverId, BaselineExactnessSummary)>,
}

/// Production solvers compared against the oracle in baseline gates.
#[must_use]
pub fn production_baseline_solvers() -> [BaselineSolverId; 3] {
    [
        BaselineSolverId::ThetaStar,
        BaselineSolverId::LazyThetaStar,
        BaselineSolverId::AnyaCertified,
    ]
}

/// Compares one solver with the oracle for the same grid and request.
/// Solver errors are recorded separately from completed `NoPath` results.
///
/// # Panics
///
/// Panics if the oracle rejects the request.
pub fn compare_solver_vs_oracle(
    corpus: BaselineCorpusId,
    scenario_label: &str,
    grid: &Grid,
    request: AnyAngleSearchRequest,
    solver: BaselineSolverId,
) -> OracleComparisonRecord {
    let oracle = oracle_outcome(grid, request);
    compare_solver_against_oracle(corpus, scenario_label, grid, request, solver, &oracle)
}

fn oracle_outcome(
    grid: &Grid,
    request: AnyAngleSearchRequest,
) -> SearchOutcome<condor_grid::AnyAnglePath, condor_grid::AnyAngleSearchStats> {
    AnyAngleVisibilityGraphOracle
        .search(grid, request)
        .expect("oracle request should be valid")
}

fn compare_solver_against_oracle(
    corpus: BaselineCorpusId,
    scenario_label: &str,
    grid: &Grid,
    request: AnyAngleSearchRequest,
    solver: BaselineSolverId,
    oracle: &SearchOutcome<condor_grid::AnyAnglePath, condor_grid::AnyAngleSearchStats>,
) -> OracleComparisonRecord {
    let solver_result = run_solver(grid, request, solver);
    build_record(corpus, scenario_label, solver, oracle, &solver_result, grid)
}

fn run_solver(
    grid: &Grid,
    request: AnyAngleSearchRequest,
    solver: BaselineSolverId,
) -> AnyAngleSearchResult {
    match solver {
        BaselineSolverId::ThetaStar => ThetaStar.search(grid, request),
        BaselineSolverId::LazyThetaStar => LazyThetaStar.search(grid, request),
        BaselineSolverId::AnyaCertified => Anya.search(grid, request),
        BaselineSolverId::VisibilityGraphOracle => {
            AnyAngleVisibilityGraphOracle.search(grid, request)
        }
    }
}

fn build_record(
    corpus: BaselineCorpusId,
    scenario_label: &str,
    solver: BaselineSolverId,
    oracle: &SearchOutcome<condor_grid::AnyAnglePath, condor_grid::AnyAngleSearchStats>,
    solver_result: &AnyAngleSearchResult,
    grid: &Grid,
) -> OracleComparisonRecord {
    let oracle_found = oracle.is_found();
    let solver_found = solver_result.as_ref().is_ok_and(SearchOutcome::is_found);
    let solver_error = solver_result.as_ref().err().copied();
    let reachability_match = solver_error.is_none() && oracle_found == solver_found;

    let oracle_cost = oracle.path().map(|path| path.cost());
    let solver_cost = solver_result
        .as_ref()
        .ok()
        .and_then(|outcome| outcome.path().map(|path| path.cost()));

    let path_legal = solver_result.as_ref().ok().is_none_or(|outcome| {
        outcome
            .path()
            .map(|path| path_is_legal(grid, path.points()))
            .unwrap_or(true)
    });

    let path_point_count = solver_result
        .as_ref()
        .ok()
        .and_then(|outcome| outcome.path().map(|path| path.points().len()));

    let visited_nodes = solver_result
        .as_ref()
        .ok()
        .map(|outcome| outcome.stats().visited_nodes)
        .unwrap_or(0);

    let (absolute_cost_delta, relative_cost_delta) =
        cost_deltas(oracle_found, oracle_cost, solver_found, solver_cost);

    let exact_match = reachability_match
        && path_legal
        && match (oracle_found, oracle_cost, solver_found, solver_cost) {
            (false, _, false, _) => true,
            (true, Some(left), true, Some(right)) => approximately_equal(left, right),
            _ => false,
        };

    let suboptimal = reachability_match
        && solver_found
        && oracle_found
        && path_legal
        && !exact_match
        && match (oracle_cost, solver_cost) {
            (Some(left), Some(right)) => right > left + 1e-9,
            _ => false,
        };

    let false_no_path = oracle_found && matches!(solver_result, Ok(SearchOutcome::NoPath { .. }));
    let illegal_path = solver_found && !path_legal;

    OracleComparisonRecord {
        corpus,
        scenario_label: scenario_label.to_string(),
        solver,
        oracle_found,
        solver_found,
        solver_error,
        reachability_match,
        path_legal,
        oracle_cost,
        solver_cost,
        absolute_cost_delta,
        relative_cost_delta,
        path_point_count,
        visited_nodes,
        visited_nodes_label: solver.visited_nodes_label(),
        exact_match,
        suboptimal,
        false_no_path,
        illegal_path,
    }
}

fn path_is_legal(grid: &Grid, points: &[Point2]) -> bool {
    if points.len() < 2 {
        return true;
    }
    points
        .windows(2)
        .all(|pair| segment_is_legal(grid, pair[0], pair[1]))
}

fn cost_deltas(
    oracle_found: bool,
    oracle_cost: Option<f64>,
    solver_found: bool,
    solver_cost: Option<f64>,
) -> (Option<f64>, Option<f64>) {
    if !oracle_found || !solver_found {
        return (None, None);
    }
    let (Some(left), Some(right)) = (oracle_cost, solver_cost) else {
        return (None, None);
    };
    let absolute = (right - left).abs();
    let relative = if left.abs() <= 1e-12 {
        None
    } else {
        Some(absolute / left)
    };
    (Some(absolute), relative)
}

/// Evaluates the correctness and v2 packs, all 3×3 obstacle masks and vertex
/// pairs, a 4×4 sample, and seeded differential cases.
pub fn evaluate_all_baseline_corpora() -> BaselineHarnessReport {
    let mut records = Vec::new();
    records.extend(evaluate_correctness_pack());
    records.extend(evaluate_baseline_corpus_v2());
    records.extend(evaluate_exhaustive_3x3());
    records.extend(evaluate_stratified_4x4());
    records.extend(evaluate_seeded_differential());
    BaselineHarnessReport {
        summaries: summarize_records(&records),
        records,
    }
}

/// Evaluates production solvers on the correctness pack only.
pub fn evaluate_correctness_pack_baseline() -> BaselineHarnessReport {
    let records = evaluate_correctness_pack();
    BaselineHarnessReport {
        summaries: summarize_records(&records),
        records,
    }
}

/// Runs Theta* and Lazy Theta* on the correctness pack and the v2 short
/// direct-LOS, no-path, and open-32 smoke cases.
pub fn evaluate_standalone_promotion_smoke() -> BaselineHarnessReport {
    let standalone = [BaselineSolverId::ThetaStar, BaselineSolverId::LazyThetaStar];
    let mut records = Vec::new();
    records.extend(evaluate_correctness_pack_for_solvers(&standalone));
    let pack = load_any_angle_baseline_corpus_v2().expect("baseline corpus v2 should load");
    let smoke: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| {
            scenario.scenario_id == V2_DIRECT_LOS_ORACLE_SMOKE_ID
                || scenario.slice == "v2-no-path"
                || scenario.scenario_id == "aa-v2-open-32"
        })
        .collect();
    let smoke_pack = AnyAngleBenchmarkPack {
        pack_id: pack.pack_id.clone(),
        format_version: pack.format_version,
        scenarios: smoke.into_iter().cloned().collect(),
    };
    records.extend(evaluate_benchmark_pack_for_solvers(
        &smoke_pack,
        BaselineCorpusId::BaselineCorpusV2,
        &standalone,
    ));
    BaselineHarnessReport {
        summaries: summarize_records(&records),
        records,
    }
}

/// Runs Theta* and Lazy Theta* on the full correctness and v2 packs.
pub fn evaluate_standalone_promotion_corpora() -> BaselineHarnessReport {
    let mut records = Vec::new();
    let standalone = [BaselineSolverId::ThetaStar, BaselineSolverId::LazyThetaStar];
    records.extend(evaluate_correctness_pack_for_solvers(&standalone));
    records.extend(evaluate_baseline_corpus_v2_for_solvers(&standalone));
    BaselineHarnessReport {
        summaries: summarize_records(&records),
        records,
    }
}

/// Adds public Anya comparisons to [`evaluate_standalone_promotion_smoke`].
///
/// Anya runs on the correctness pack and only `aa-v2-direct-los-short-32`
/// from the v2 pack.
pub fn evaluate_promotion_corpora() -> BaselineHarnessReport {
    let mut records = Vec::new();
    records.extend(evaluate_correctness_pack_for_solvers(&[
        BaselineSolverId::AnyaCertified,
    ]));
    records.extend(evaluate_standalone_promotion_smoke().records);
    records.extend(evaluate_v2_direct_los_for_solver(
        BaselineSolverId::AnyaCertified,
    ));
    BaselineHarnessReport {
        summaries: summarize_records(&records),
        records,
    }
}

fn evaluate_v2_direct_los_for_solver(solver: BaselineSolverId) -> Vec<OracleComparisonRecord> {
    let pack = load_any_angle_baseline_corpus_v2().expect("baseline corpus v2 should load");
    let direct_los: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.scenario_id == V2_DIRECT_LOS_ORACLE_SMOKE_ID)
        .cloned()
        .collect();
    let slice_pack = AnyAngleBenchmarkPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios: direct_los,
    };
    evaluate_benchmark_pack_for_solvers(
        &slice_pack,
        BaselineCorpusId::BaselineCorpusV2,
        std::slice::from_ref(&solver),
    )
}

fn summarize_records(
    records: &[OracleComparisonRecord],
) -> Vec<(BaselineCorpusId, BaselineSolverId, BaselineExactnessSummary)> {
    let mut buckets: Vec<(BaselineCorpusId, BaselineSolverId, BaselineExactnessSummary)> =
        Vec::new();
    for record in records {
        if let Some((_, _, summary)) = buckets
            .iter_mut()
            .find(|(corpus, solver, _)| *corpus == record.corpus && *solver == record.solver)
        {
            summary.absorb(record);
        } else {
            let mut summary = BaselineExactnessSummary::default();
            summary.absorb(record);
            buckets.push((record.corpus, record.solver, summary));
        }
    }
    buckets.sort_by(|left, right| {
        left.0
            .name()
            .cmp(right.0.name())
            .then_with(|| left.1.name().cmp(right.1.name()))
    });
    buckets
}

fn evaluate_correctness_pack() -> Vec<OracleComparisonRecord> {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    evaluate_correctness_scenarios(&pack)
}

fn evaluate_correctness_scenarios(pack: &AnyAngleCorrectnessPack) -> Vec<OracleComparisonRecord> {
    evaluate_correctness_scenarios_for_solvers(pack, &production_baseline_solvers())
}

fn evaluate_correctness_pack_for_solvers(
    solvers: &[BaselineSolverId],
) -> Vec<OracleComparisonRecord> {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    evaluate_correctness_scenarios_for_solvers(&pack, solvers)
}

fn evaluate_correctness_scenarios_for_solvers(
    pack: &AnyAngleCorrectnessPack,
    solvers: &[BaselineSolverId],
) -> Vec<OracleComparisonRecord> {
    let mut records = Vec::new();
    for scenario in &pack.scenarios {
        let oracle = oracle_outcome(&scenario.grid, scenario.request);
        for &solver in solvers {
            records.push(compare_solver_against_oracle(
                BaselineCorpusId::CorrectnessPackV0,
                &scenario.scenario_id,
                &scenario.grid,
                scenario.request,
                solver,
                &oracle,
            ));
        }
    }
    records
}

fn evaluate_baseline_corpus_v2() -> Vec<OracleComparisonRecord> {
    let pack = load_any_angle_baseline_corpus_v2().expect("baseline corpus v2 should load");
    evaluate_benchmark_pack(&pack, BaselineCorpusId::BaselineCorpusV2)
}

fn evaluate_baseline_corpus_v2_for_solvers(
    solvers: &[BaselineSolverId],
) -> Vec<OracleComparisonRecord> {
    let pack = load_any_angle_baseline_corpus_v2().expect("baseline corpus v2 should load");
    evaluate_benchmark_pack_for_solvers(&pack, BaselineCorpusId::BaselineCorpusV2, solvers)
}

fn evaluate_benchmark_pack(
    pack: &AnyAngleBenchmarkPack,
    corpus: BaselineCorpusId,
) -> Vec<OracleComparisonRecord> {
    evaluate_benchmark_pack_for_solvers(pack, corpus, &production_baseline_solvers())
}

fn evaluate_benchmark_pack_for_solvers(
    pack: &AnyAngleBenchmarkPack,
    corpus: BaselineCorpusId,
    solvers: &[BaselineSolverId],
) -> Vec<OracleComparisonRecord> {
    let mut records = Vec::new();
    for scenario in &pack.scenarios {
        let oracle = oracle_outcome(&scenario.grid, scenario.request);
        for &solver in solvers {
            records.push(compare_solver_against_oracle(
                corpus,
                &scenario.scenario_id,
                &scenario.grid,
                scenario.request,
                solver,
                &oracle,
            ));
        }
    }
    records
}

fn evaluate_exhaustive_3x3() -> Vec<OracleComparisonRecord> {
    let mut records = Vec::new();
    for mask in 0u16..(1 << 9) {
        let grid = grid_from_mask(3, 3, u64::from(mask), 9);
        for sy in 0..=3 {
            for sx in 0..=3 {
                for gy in 0..=3 {
                    for gx in 0..=3 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        let label = format!("3x3 mask={mask:09b} ({sx},{sy})->({gx},{gy})");
                        let oracle = oracle_outcome(&grid, request);
                        for solver in production_baseline_solvers() {
                            records.push(compare_solver_against_oracle(
                                BaselineCorpusId::Exhaustive3x3,
                                &label,
                                &grid,
                                request,
                                solver,
                                &oracle,
                            ));
                        }
                    }
                }
            }
        }
    }
    records
}

fn evaluate_stratified_4x4() -> Vec<OracleComparisonRecord> {
    let endpoints = [
        (0, 0, 4, 4),
        (0, 4, 4, 0),
        (2, 0, 2, 4),
        (0, 2, 4, 2),
        (1, 1, 3, 3),
        (4, 0, 0, 4),
    ];
    let mut records = Vec::new();
    for mask in (0u16..=u16::MAX).step_by(1024) {
        let grid = grid_from_mask(4, 4, u64::from(mask), 16);
        for (sx, sy, gx, gy) in endpoints {
            let request = AnyAngleSearchRequest::new(
                Point2::new(sx as f64, sy as f64),
                Point2::new(gx as f64, gy as f64),
            );
            let label = format!("4x4 mask={mask:016b} ({sx},{sy})->({gx},{gy})");
            let oracle = oracle_outcome(&grid, request);
            for solver in production_baseline_solvers() {
                records.push(compare_solver_against_oracle(
                    BaselineCorpusId::Stratified4x4,
                    &label,
                    &grid,
                    request,
                    solver,
                    &oracle,
                ));
            }
        }
    }
    records
}

fn evaluate_seeded_differential() -> Vec<OracleComparisonRecord> {
    let sizes = [(5usize, 5usize), (8, 8), (12, 12), (16, 16)];
    let seeds = [11_u64, 29, 101, 503];
    let mut records = Vec::new();
    for (width, height) in sizes {
        for seed in seeds {
            let grid = seeded_grid(width, height, seed);
            for sy in [0, height / 2, height] {
                for sx in [0, width / 2, width] {
                    for gy in [0, height / 2, height] {
                        for gx in [0, width / 2, width] {
                            let request = AnyAngleSearchRequest::new(
                                Point2::new(sx as f64, sy as f64),
                                Point2::new(gx as f64, gy as f64),
                            );
                            let label =
                                format!("{width}x{height} seed={seed} ({sx},{sy})->({gx},{gy})");
                            let oracle = oracle_outcome(&grid, request);
                            for solver in production_baseline_solvers() {
                                records.push(compare_solver_against_oracle(
                                    BaselineCorpusId::SeededDifferential,
                                    &label,
                                    &grid,
                                    request,
                                    solver,
                                    &oracle,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    records
}

fn grid_from_mask(width: usize, height: usize, mask: u64, cell_count: usize) -> Grid {
    let mut grid = Grid::new(width, height).expect("grid");
    for cell in 0..cell_count {
        if mask & (1 << cell) != 0 {
            let x = cell % width;
            let y = cell / width;
            grid.set_cell(Point::new(x, y), Cell::Blocked)
                .expect("block");
        }
    }
    grid
}

fn seeded_grid(width: usize, height: usize, seed: u64) -> Grid {
    let mut grid = Grid::new(width, height).expect("grid");
    let mut state = seed;
    let cells = width * height;
    for cell in 0..cells {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        if state.is_multiple_of(4) {
            let x = cell % width;
            let y = cell / width;
            grid.set_cell(Point::new(x, y), Cell::Blocked)
                .expect("block");
        }
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_errors_are_neither_missed_routes_nor_exact_matches() {
        let grid = Grid::new(1, 1).expect("grid");
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(1.0, 1.0));
        let error =
            AnyAngleSearchError::BudgetExhausted(condor_core::BudgetExhausted::Expansions {
                limit: 0,
                expansions: 0,
            });
        let mut summary = BaselineExactnessSummary::default();
        for oracle in [
            oracle_outcome(&grid, request),
            SearchOutcome::no_path(Default::default()),
        ] {
            let record = build_record(
                BaselineCorpusId::CorrectnessPackV0,
                "budget exhausted",
                BaselineSolverId::ThetaStar,
                &oracle,
                &Err(error),
                &grid,
            );
            assert_eq!(record.solver_error, Some(error));
            assert!(!record.false_no_path);
            assert!(!record.exact_match);
            assert!(!record.reachability_match);
            summary.absorb(&record);
        }
        assert_eq!(summary.false_no_paths, 0);
        assert_eq!(summary.exact_mismatches, 2);
        assert_eq!(summary.reachability_mismatches, 2);
    }

    #[test]
    fn correctness_pack_oracle_self_comparison_is_exact() {
        let pack = load_any_angle_correctness_pack().expect("pack");
        for scenario in &pack.scenarios {
            let record = compare_solver_vs_oracle(
                BaselineCorpusId::CorrectnessPackV0,
                &scenario.scenario_id,
                &scenario.grid,
                scenario.request,
                BaselineSolverId::VisibilityGraphOracle,
            );
            assert!(
                record.exact_match,
                "oracle mismatch on {}",
                scenario.scenario_id
            );
        }
    }
}
