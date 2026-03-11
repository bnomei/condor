use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use condor::{
    AStar, Bfs, BidirectionalBfs, JumpPointSearch, Pathfinder, RectangularSymmetryReduction,
    SearchRequest, SearchResult,
};
use serde::{Deserialize, Serialize};

#[path = "../benches/scenario_pack.rs"]
mod scenario_pack;

const BENCHMARK_COMMAND: &str = "cargo bench --bench baseline";
const MANIFEST_PATH: &str = "fixtures/benchmark_scenario_pack_v0.toml";

#[derive(Debug, Serialize)]
struct BenchmarkReport {
    format_version: u32,
    benchmark_command: String,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Serialize)]
struct ScenarioReport {
    benchmark_id: String,
    scenario_id: String,
    family: String,
    slice: String,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    result_found: bool,
    path_cost: Option<usize>,
    visited_nodes: usize,
    timing_ns: TimingNs,
}

#[derive(Debug, Serialize)]
struct TimingNs {
    slope_point_estimate: f64,
    slope_confidence_lower: f64,
    slope_confidence_upper: f64,
    median_point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionEstimates {
    median: CriterionStatistic,
    slope: Option<CriterionStatistic>,
}

#[derive(Debug, Deserialize)]
struct CriterionStatistic {
    confidence_interval: CriterionConfidenceInterval,
    point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionConfidenceInterval {
    lower_bound: f64,
    upper_bound: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let pack = scenario_pack::load_scenario_pack()?;
    let (algorithm, output_path) = algorithm_and_output_path_from_args(&pack.pack_id)?;

    if pack.format_version != 1 {
        return Err(format!(
            "unexpected benchmark scenario-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    let scenarios = pack
        .scenarios
        .iter()
        .map(|scenario| {
            let benchmark_id = scenario.benchmark_id(algorithm.name());
            let result = algorithm.search(&scenario.grid, scenario.request);
            let estimates = load_estimates(&benchmark_id)?;
            let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                width: scenario.width,
                height: scenario.height,
                movement_model: scenario.movement_model.clone(),
                cost_model: scenario.cost_model.clone(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                result_found: result.is_found(),
                path_cost: result.stats.path_cost,
                visited_nodes: result.stats.visited_nodes,
                timing_ns: TimingNs {
                    slope_point_estimate: slope.point_estimate,
                    slope_confidence_lower: slope.confidence_interval.lower_bound,
                    slope_confidence_upper: slope.confidence_interval.upper_bound,
                    median_point_estimate: estimates.median.point_estimate,
                },
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = BenchmarkReport {
        format_version: 1,
        benchmark_command: BENCHMARK_COMMAND.to_string(),
        algorithm: algorithm.name().to_string(),
        pack_id: pack.pack_id,
        manifest_path: MANIFEST_PATH.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        scenarios,
    };

    write_report(&output_path, &report)?;
    println!("{}", output_path.display());

    Ok(())
}

fn algorithm_and_output_path_from_args(
    pack_id: &str,
) -> Result<(AlgorithmKind, PathBuf), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => {
            let algorithm = AlgorithmKind::Bfs;
            Ok((algorithm, algorithm.default_output_path(pack_id)))
        }
        [single] => match single.parse::<AlgorithmKind>() {
            Ok(algorithm) => Ok((algorithm, algorithm.default_output_path(pack_id))),
            Err(_) => Ok((AlgorithmKind::Bfs, PathBuf::from(single))),
        },
        [algorithm, output_path] => Ok((
            algorithm.parse::<AlgorithmKind>()?,
            PathBuf::from(output_path),
        )),
        _ => Err(
            "usage: cargo run --example capture_benchmark_report -- [bfs|astar|bidirectional-bfs|jump-point-search|rectangular-symmetry-reduction] [output-path]".into(),
        ),
    }
}

fn load_estimates(benchmark_id: &str) -> Result<CriterionEstimates, Box<dyn Error>> {
    let path = criterion_estimates_path(benchmark_id)?;
    let raw = fs::read_to_string(&path).map_err(|error| {
        format!(
            "failed to read Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
    })?;

    serde_json::from_str(&raw).map_err(|error| {
        format!(
            "failed to parse Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
        .into()
    })
}

fn criterion_estimates_path(benchmark_id: &str) -> Result<PathBuf, Box<dyn Error>> {
    let criterion_root = Path::new("target").join("criterion");
    let expected_name = criterion_directory_name(benchmark_id);
    let exact_path = criterion_root
        .join(&expected_name)
        .join("new")
        .join("estimates.json");
    if exact_path.exists() {
        return Ok(exact_path);
    }

    let mut matches = Vec::new();
    for entry in fs::read_dir(&criterion_root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let directory_name = entry.file_name();
        let directory_name = directory_name.to_string_lossy();
        if !expected_name.starts_with(directory_name.as_ref()) {
            continue;
        }

        let candidate_path = entry.path().join("new").join("estimates.json");
        if candidate_path.exists() {
            matches.push(candidate_path);
        }
    }

    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(format!(
            "failed to resolve Criterion estimates directory for '{benchmark_id}' under '{}'",
            criterion_root.display()
        )
        .into()),
        _ => Err(format!(
            "resolved multiple Criterion estimate directories for '{benchmark_id}' under '{}'",
            criterion_root.display()
        )
        .into()),
    }
}

fn write_report(path: &Path, report: &BenchmarkReport) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(report)?;
    fs::write(path, json)?;
    Ok(())
}

fn criterion_directory_name(benchmark_id: &str) -> String {
    benchmark_id.replace('/', "_")
}

#[derive(Debug, Clone, Copy)]
enum AlgorithmKind {
    Bfs,
    AStar,
    BidirectionalBfs,
    JumpPointSearch,
    RectangularSymmetryReduction,
}

impl AlgorithmKind {
    fn name(self) -> &'static str {
        match self {
            Self::Bfs => "bfs",
            Self::AStar => "astar",
            Self::BidirectionalBfs => "bidirectional-bfs",
            Self::JumpPointSearch => "jump-point-search",
            Self::RectangularSymmetryReduction => "rectangular-symmetry-reduction",
        }
    }

    fn default_output_path(self, pack_id: &str) -> PathBuf {
        Path::new("artifacts")
            .join("benchmark-reports")
            .join(format!("{}-{pack_id}.json", self.name()))
    }

    fn search(self, grid: &condor::Grid, request: SearchRequest) -> SearchResult {
        match self {
            Self::Bfs => Bfs.search(grid, request),
            Self::AStar => AStar.search(grid, request),
            Self::BidirectionalBfs => BidirectionalBfs.search(grid, request),
            Self::JumpPointSearch => JumpPointSearch.search(grid, request),
            Self::RectangularSymmetryReduction => {
                RectangularSymmetryReduction.search(grid, request)
            }
        }
    }
}

impl std::str::FromStr for AlgorithmKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "bfs" => Ok(Self::Bfs),
            "astar" => Ok(Self::AStar),
            "bidirectional-bfs" => Ok(Self::BidirectionalBfs),
            "jump-point-search" => Ok(Self::JumpPointSearch),
            "rectangular-symmetry-reduction" => Ok(Self::RectangularSymmetryReduction),
            _ => Err(format!("unsupported algorithm '{value}'")),
        }
    }
}
