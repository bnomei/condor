//! Write JSON timings for `ContinuousShortestPathMap` preprocessing and
//! fixed-source queries. The default pack uses one map per starter scene;
//! `stress` reuses a single map for the exact `repeated-query-static` scenes.
//!
//! Usage:
//! ```sh
//! cargo run -p condor-bench --example capture_continuous_shortest_path_map_report
//! cargo run -p condor-bench --example capture_continuous_shortest_path_map_report -- stress
//! cargo run -p condor-bench --example capture_continuous_shortest_path_map_report -- stress path.json
//! ```

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor_geometry::{
    continuous::{PolygonPathfinder, PolygonSearchResult},
    polygonal::{Point2, PolygonSearchRequest},
    shortest_path_map::{
        ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    },
    visibility_graph::VisibilityGraph,
};
use condor_harness::polygonal::{
    PolygonSceneFixture, PolygonSceneOracle, PolygonScenePack, load_polygon_scene_pack,
    load_polygon_scene_stress_pack,
};
use serde::Serialize;

const STARTER_MANIFEST_PATH: &str = "fixtures/polygon_scene_pack_v0.toml";
const STRESS_MANIFEST_PATH: &str = "fixtures/polygon_scene_stress_pack_v0.toml";
const EPSILON: f64 = 1e-9;

/// Polygon scene pack and grouping policy for fixed-source queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackSelection {
    Starter,
    Stress,
}

#[derive(Debug, Serialize)]
struct ContinuousShortestPathMapReport {
    format_version: u32,
    algorithm: String,
    baseline_algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    reuse_claim: String,
    scenes: Vec<ContinuousShortestPathMapSceneReport>,
}

#[derive(Debug, Serialize)]
struct ContinuousShortestPathMapSceneReport {
    benchmark_id: String,
    scene_id: String,
    family: String,
    slice: String,
    movement_model: String,
    cost_model: String,
    obstacle_count: usize,
    source: PointReport,
    benchmark_reason: String,
    preprocess_timing_ns: u128,
    query_count: usize,
    queries: Vec<ContinuousShortestPathMapQueryReport>,
}

#[derive(Debug, Serialize)]
struct ContinuousShortestPathMapQueryReport {
    query_id: String,
    query_role: String,
    query_index: usize,
    goal: PointReport,
    result_found: bool,
    exact_result_found: bool,
    path_cost: Option<f64>,
    exact_path_cost: Option<f64>,
    visited_nodes: usize,
    exact_visited_nodes: usize,
    query_timing_ns: u128,
}

#[derive(Debug, Serialize)]
struct PointReport {
    x: f64,
    y: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let (selection, output_path) = parse_args()?;
    capture_report_for(selection, &output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

fn parse_args() -> Result<(PackSelection, PathBuf), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let first = args.next();
    match first.as_deref() {
        None => Ok((
            PackSelection::Starter,
            default_output_path(PackSelection::Starter),
        )),
        Some("starter") => {
            let path = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| default_output_path(PackSelection::Starter));
            Ok((PackSelection::Starter, path))
        }
        Some("stress") => {
            let path = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| default_output_path(PackSelection::Stress));
            Ok((PackSelection::Stress, path))
        }
        Some(path) => Ok((PackSelection::Starter, PathBuf::from(path))),
    }
}

/// Write the starter report using fixture goals and witness waypoints.
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    capture_report_for(PackSelection::Starter, output_path)
}

/// Write the selected report only if every query agrees with `VisibilityGraph`
/// on reachability and path cost (absolute tolerance `1e-9`).
pub fn capture_report_for(
    selection: PackSelection,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let (pack, manifest_path, evidence_role) = match selection {
        PackSelection::Starter => {
            let pack = load_polygon_scene_pack()?;
            (pack, STARTER_MANIFEST_PATH, "repeated-fixed-source-capture")
        }
        PackSelection::Stress => {
            let pack = load_polygon_scene_stress_pack()?;
            (
                pack,
                STRESS_MANIFEST_PATH,
                "repeated-fixed-source-stress-capture",
            )
        }
    };

    let scenes = match selection {
        PackSelection::Starter => pack
            .scenes
            .iter()
            .map(capture_scene)
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?,
        PackSelection::Stress => capture_stress_repeated_query_groups(&pack)?,
    };

    let report = ContinuousShortestPathMapReport {
        format_version: 1,
        algorithm: "continuous-shortest-path-map".to_string(),
        baseline_algorithm: "visibility-graph".to_string(),
        pack_id: pack.pack_id,
        manifest_path: manifest_path.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: evidence_role.to_string(),
        reuse_claim: "preprocess once per source and issue one or more exact polygonal queries"
            .to_string(),
        scenes,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn capture_stress_repeated_query_groups(
    pack: &PolygonScenePack,
) -> Result<Vec<ContinuousShortestPathMapSceneReport>, Box<dyn Error>> {
    let repeated: Vec<&PolygonSceneFixture> = pack
        .scenes
        .iter()
        .filter(|scene| scene.family == "repeated-query-static")
        .filter(|scene| matches!(scene.oracle, PolygonSceneOracle::ExactPathCost { .. }))
        .collect();
    if repeated.is_empty() {
        return Err("stress pack has no exact repeated-query-static scenes".into());
    }

    // Map reuse requires identical geometry across fixtures; only the source is checked here.
    let source = repeated[0].request.start;
    if !repeated
        .iter()
        .all(|scene| points_equal(scene.request.start, source))
    {
        return Err(
            "stress repeated-query-static scenes must share a common source for SPM group capture"
                .into(),
        );
    }

    let anchor = repeated[0];
    let builder = ContinuousShortestPathMap;
    let baseline = VisibilityGraph;

    let preprocess_started = Instant::now();
    let map = builder.preprocess(&anchor.scene, source)?;
    let preprocess_timing_ns = preprocess_started.elapsed().as_nanos();

    let mut queries = Vec::new();
    for (query_index, fixture) in repeated.iter().enumerate() {
        let role = "stress-repeated-goal";
        let goal = fixture.request.goal;
        queries.push(capture_query(
            fixture,
            &map,
            baseline,
            query_index,
            role,
            goal,
        )?);
    }

    Ok(vec![ContinuousShortestPathMapSceneReport {
        benchmark_id: format!("{}/stress-repeated-query-group", map.name()),
        scene_id: "stress-repeated-query-group".to_string(),
        family: "repeated-query-static".to_string(),
        slice: "stress".to_string(),
        movement_model: "continuous-2d".to_string(),
        cost_model: "euclidean-exact".to_string(),
        obstacle_count: anchor.scene.obstacles.len(),
        source: PointReport::from(source),
        benchmark_reason: format!(
            "SPM preprocess-once multi-goal on stress repeated-query-static ({} goals); costs validated vs VisibilityGraph",
            queries.len()
        ),
        preprocess_timing_ns,
        query_count: queries.len(),
        queries,
    }])
}

fn capture_scene(
    fixture: &PolygonSceneFixture,
) -> Result<ContinuousShortestPathMapSceneReport, Box<dyn Error>> {
    let builder = ContinuousShortestPathMap;
    let baseline = VisibilityGraph;
    let source = fixture.request.start;

    let preprocess_started = Instant::now();
    let map = builder.preprocess(&fixture.scene, source)?;
    let preprocess_timing_ns = preprocess_started.elapsed().as_nanos();

    let goals = repeated_query_goals(fixture);
    let queries = goals
        .iter()
        .enumerate()
        .map(|(query_index, goal)| {
            capture_query(fixture, &map, baseline, query_index, goal.role, goal.point)
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    Ok(ContinuousShortestPathMapSceneReport {
        benchmark_id: fixture.benchmark_id(map.name()),
        scene_id: fixture.scene_id.clone(),
        family: fixture.family.clone(),
        slice: fixture.benchmark_slice().to_string(),
        movement_model: "continuous-2d".to_string(),
        cost_model: "euclidean-exact".to_string(),
        obstacle_count: fixture.scene.obstacles.len(),
        source: PointReport::from(source),
        benchmark_reason: format!(
            "{}; reused fixed-source query_count={}",
            fixture.benchmark_reason(),
            queries.len()
        ),
        preprocess_timing_ns,
        query_count: queries.len(),
        queries,
    })
}

fn capture_query(
    fixture: &PolygonSceneFixture,
    map: &impl PolygonShortestPathMap,
    baseline: impl PolygonPathfinder,
    query_index: usize,
    query_role: &'static str,
    goal: Point2,
) -> Result<ContinuousShortestPathMapQueryReport, Box<dyn Error>> {
    let query_started = Instant::now();
    let result = map.query(goal);
    let query_timing_ns = query_started.elapsed().as_nanos();
    let exact_result = baseline.search(
        &fixture.scene,
        PolygonSearchRequest::new(fixture.request.start, goal),
    );

    validate_against_exact(fixture, query_role, goal, &result, &exact_result)?;
    let outcome = result?;
    let exact_outcome = exact_result?;

    Ok(ContinuousShortestPathMapQueryReport {
        query_id: format!(
            "{}/query-{query_index}-{query_role}",
            fixture.benchmark_id(map.name())
        ),
        query_role: query_role.to_string(),
        query_index,
        goal: PointReport::from(goal),
        result_found: outcome.is_found(),
        exact_result_found: exact_outcome.is_found(),
        path_cost: outcome.cost(),
        exact_path_cost: exact_outcome.cost(),
        visited_nodes: outcome.visited_nodes(),
        exact_visited_nodes: exact_outcome.visited_nodes(),
        query_timing_ns,
    })
}

fn validate_against_exact(
    fixture: &PolygonSceneFixture,
    query_role: &str,
    goal: Point2,
    result: &PolygonSearchResult,
    exact_result: &PolygonSearchResult,
) -> Result<(), Box<dyn Error>> {
    let result = result.as_ref().map_err(|error| *error)?;
    let exact_result = exact_result.as_ref().map_err(|error| *error)?;
    if result.is_found() != exact_result.is_found() {
        return Err(format!(
            "ContinuousShortestPathMap found={} but VisibilityGraph found={} for {} query_role={} goal=({}, {})",
            result.is_found(),
            exact_result.is_found(),
            fixture.scene_id,
            query_role,
            goal.x,
            goal.y
        )
        .into());
    }

    match (result.cost(), exact_result.cost()) {
        (Some(actual), Some(expected)) if (actual - expected).abs() <= EPSILON => Ok(()),
        (Some(actual), Some(expected)) => Err(format!(
            "ContinuousShortestPathMap cost {actual} differs from VisibilityGraph cost {expected} for {} query_role={} goal=({}, {})",
            fixture.scene_id, query_role, goal.x, goal.y
        )
        .into()),
        (None, None) => Ok(()),
        _ => Err(format!(
            "ContinuousShortestPathMap and VisibilityGraph returned mismatched cost presence for {} query_role={} goal=({}, {})",
            fixture.scene_id, query_role, goal.x, goal.y
        )
        .into()),
    }
}

#[derive(Debug, Clone, Copy)]
struct RepeatedQueryGoal {
    role: &'static str,
    point: Point2,
}

fn repeated_query_goals(fixture: &PolygonSceneFixture) -> Vec<RepeatedQueryGoal> {
    let mut goals = Vec::new();

    match &fixture.oracle {
        PolygonSceneOracle::ExactPathCost { witness_path, .. } => {
            for point in witness_path.iter().copied().skip(1) {
                push_goal(
                    &mut goals,
                    if points_equal(point, fixture.request.goal) {
                        "fixture-goal"
                    } else {
                        "witness-waypoint"
                    },
                    point,
                );
            }
        }
        PolygonSceneOracle::NoPath { .. } => {
            push_goal(&mut goals, "fixture-goal", fixture.request.goal);
        }
    }

    goals
}

fn push_goal(goals: &mut Vec<RepeatedQueryGoal>, role: &'static str, point: Point2) {
    if goals.iter().any(|goal| points_equal(goal.point, point)) {
        return;
    }

    goals.push(RepeatedQueryGoal { role, point });
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

impl From<Point2> for PointReport {
    fn from(point: Point2) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

fn default_output_path(selection: PackSelection) -> PathBuf {
    let name = match selection {
        PackSelection::Starter => "continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
        PackSelection::Stress => {
            "continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json"
        }
    };
    condor_bench::output::report_output_path(name)
}
