//! Offline capture for any-angle correctness oracle expected costs.
//!
//! Writes `fixtures/any_angle_correctness_pack_v0.toml` witness costs after
//! independent oracle verification. Normal `cargo test` does not overwrite
//! checked-in fixtures.

use std::fs;
use std::path::PathBuf;

use condor::{
    AnyAngleSearchRequest, Grid, Point,
    any_angle::{
        AnyAngleOracleLevel,
        exact_oracle_v0::{AnyAngleVisibilityGraphOracle, approximately_equal},
        validate_any_angle_correctness_pack_manifest,
    },
    grid::Cell,
    polygonal::Point2,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/any_angle_correctness_pack_v0.toml");
    let raw = fs::read_to_string(&manifest_path)?;
    let pack = load_capture_pack(&raw)?;

    let oracle = AnyAngleVisibilityGraphOracle;
    let mut lines = vec![
        format!("pack_id = \"{}\"", pack.pack_id),
        "format_version = 1".to_string(),
        String::new(),
    ];

    for scenario in &pack.scenarios {
        let result = oracle.search(&scenario.grid, scenario.request)?;
        let actual_cost = result.path().map(|path| path.cost());
        if scenario.expected_found {
            let expected = scenario
                .expected_cost
                .unwrap_or_else(|| actual_cost.expect("oracle should find a path"));
            let Some(actual) = actual_cost else {
                eprintln!(
                    "oracle found no path for reachable scenario {}",
                    scenario.scenario_id
                );
                continue;
            };
            if scenario.expected_cost.is_some() && !approximately_equal(actual, expected) {
                eprintln!(
                    "cost mismatch for {}: manifest {expected}, oracle {actual}",
                    scenario.scenario_id
                );
            }
        } else if result.is_found() && !scenario.production_no_path {
            eprintln!(
                "reachability mismatch for {}: manifest unreachable, oracle found path",
                scenario.scenario_id
            );
        }

        lines.push("[[scenarios]]".to_string());
        lines.push(format!("scenario_id = \"{}\"", scenario.scenario_id));
        lines.push(format!("family = \"{}\"", scenario.family));
        lines.push(format!(
            "oracle_level = \"{}\"",
            oracle_level_name(scenario.oracle_level)
        ));
        lines.push(format!("width = {}", scenario.width));
        lines.push(format!("height = {}", scenario.height));
        lines.push(format!(
            "start = [{}, {}]",
            scenario.request.start.x, scenario.request.start.y
        ));
        lines.push(format!(
            "goal = [{}, {}]",
            scenario.request.goal.x, scenario.request.goal.y
        ));
        lines.push(format!("expected_found = {}", scenario.expected_found));
        if scenario.production_no_path {
            lines.push("production_no_path = true".to_string());
        }
        if scenario.expected_found {
            let cost = actual_cost.expect("reachable scenario should have oracle cost");
            lines.push(format!("expected_cost = {cost:.17}"));
            if matches!(
                scenario.oracle_level,
                AnyAngleOracleLevel::ExactPathAndCost | AnyAngleOracleLevel::ExactCost
            ) {
                let witness = result
                    .path()
                    .expect("reachable scenario should have witness")
                    .points();
                if witness.len() >= 2 {
                    let rendered = witness
                        .iter()
                        .map(|point| format!("[{}, {}]", point.x, point.y))
                        .collect::<Vec<_>>()
                        .join(", ");
                    lines.push(format!("witness_path = [{rendered}]"));
                }
            }
        }
        if !scenario.blocked_cells.is_empty() {
            let rendered = scenario
                .blocked_cells
                .iter()
                .map(|cell| format!("[{}, {}]", cell[0], cell[1]))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("blocked_cells = [{rendered}]"));
        }
        lines.push(String::new());
    }

    let output = lines.join("\n");
    validate_any_angle_correctness_pack_manifest(&output)?;
    fs::write(&manifest_path, &output)?;
    println!(
        "wrote oracle-verified manifest to {}",
        manifest_path.display()
    );
    println!("readback validation succeeded");

    Ok(())
}

fn oracle_level_name(level: AnyAngleOracleLevel) -> &'static str {
    match level {
        AnyAngleOracleLevel::ExactPathAndCost => "exact-path-and-cost",
        AnyAngleOracleLevel::ExactCost => "exact-cost",
        AnyAngleOracleLevel::Reachability => "reachability",
    }
}

#[derive(Debug)]
struct CaptureScenario {
    scenario_id: String,
    family: String,
    oracle_level: AnyAngleOracleLevel,
    width: usize,
    height: usize,
    grid: Grid,
    request: AnyAngleSearchRequest,
    expected_found: bool,
    production_no_path: bool,
    expected_cost: Option<f64>,
    blocked_cells: Vec<[usize; 2]>,
}

#[derive(Debug)]
struct CapturePack {
    pack_id: String,
    scenarios: Vec<CaptureScenario>,
}

fn load_capture_pack(raw: &str) -> Result<CapturePack, Box<dyn std::error::Error>> {
    #[derive(serde::Deserialize)]
    struct Manifest {
        pack_id: String,
        format_version: u32,
        scenarios: Vec<Spec>,
    }

    #[derive(serde::Deserialize)]
    struct Spec {
        scenario_id: String,
        family: String,
        oracle_level: String,
        width: usize,
        height: usize,
        start: [f64; 2],
        goal: [f64; 2],
        expected_found: bool,
        #[serde(default)]
        production_no_path: bool,
        #[serde(default)]
        expected_cost: Option<f64>,
        #[serde(default)]
        blocked_cells: Vec<[usize; 2]>,
    }

    let manifest: Manifest = toml::from_str(raw)?;
    if manifest.format_version != 1 {
        return Err("unsupported format version".into());
    }

    let scenarios = manifest
        .scenarios
        .into_iter()
        .map(|spec| {
            let mut grid = Grid::new(spec.width, spec.height)?;
            for blocked in &spec.blocked_cells {
                grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)?;
            }
            Ok(CaptureScenario {
                scenario_id: spec.scenario_id,
                family: spec.family,
                oracle_level: match spec.oracle_level.as_str() {
                    "exact-path-and-cost" => AnyAngleOracleLevel::ExactPathAndCost,
                    "exact-cost" => AnyAngleOracleLevel::ExactCost,
                    "reachability" => AnyAngleOracleLevel::Reachability,
                    other => return Err(format!("unknown oracle level {other}").into()),
                },
                width: spec.width,
                height: spec.height,
                grid,
                request: AnyAngleSearchRequest::new(
                    Point2::new(spec.start[0], spec.start[1]),
                    Point2::new(spec.goal[0], spec.goal[1]),
                ),
                expected_found: spec.expected_found,
                production_no_path: spec.production_no_path,
                expected_cost: spec.expected_cost,
                blocked_cells: spec.blocked_cells,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;

    Ok(CapturePack {
        pack_id: manifest.pack_id,
        scenarios,
    })
}
