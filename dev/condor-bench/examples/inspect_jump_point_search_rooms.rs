//! Write Jump Point Search scan statistics and grid topology to Markdown.
//! Pass a uniform-pack scenario ID (default `corpus-rooms-84x60`) followed by
//! an optional output path to override the default under `target/condor/inspections/`.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::output::supporting_output_path;
use condor_grid::{AStar, Bfs, JumpPointSearch, Pathfinder, Point, RectangularSymmetryReduction};
use condor_harness::benchmark_scenario_pack;

const DEFAULT_SCENARIO_ID: &str = "corpus-rooms-84x60";

fn main() -> Result<(), Box<dyn Error>> {
    let pack = benchmark_scenario_pack::load_scenario_pack()?;
    let (scenario_id, output_path) = scenario_and_output_path_from_args();
    let scenario = pack
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == scenario_id)
        .ok_or_else(|| {
            format!(
                "unknown scenario '{scenario_id}'; available ids: {}",
                pack.scenarios
                    .iter()
                    .map(|scenario| scenario.scenario_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    let inspection = JumpPointSearch.inspect(&scenario.grid, scenario.request);
    let bfs_result = Bfs.search(&scenario.grid, scenario.request);
    let astar_result = AStar.search(&scenario.grid, scenario.request);
    let rsr_result = RectangularSymmetryReduction.search(&scenario.grid, scenario.request);
    let topology = analyze_topology(&scenario.grid);
    let baseline_results = BaselineResults {
        bfs: &bfs_result,
        astar: &astar_result,
        rsr: &rsr_result,
    };

    let markdown = render_report(
        &pack.pack_id,
        pack.format_version,
        scenario,
        &inspection,
        baseline_results,
        &topology,
    );
    write_output(&output_path, &markdown)?;
    println!("{}", output_path.display());

    Ok(())
}

fn scenario_and_output_path_from_args() -> (String, PathBuf) {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (
            DEFAULT_SCENARIO_ID.to_string(),
            default_output_path(DEFAULT_SCENARIO_ID),
        ),
        [scenario_id] => (scenario_id.clone(), default_output_path(scenario_id)),
        [scenario_id, output_path] => (scenario_id.clone(), PathBuf::from(output_path)),
        _ => {
            eprintln!(
                "usage: cargo run --example inspect_jump_point_search_rooms -- [scenario-id] [output-path]"
            );
            std::process::exit(2);
        }
    }
}

fn default_output_path(scenario_id: &str) -> PathBuf {
    supporting_output_path(
        "inspections",
        format!(
            "jump-point-search-{}-diagnostics.md",
            scenario_id.replace('/', "-")
        ),
    )
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct TopologySummary {
    walkable_cells: usize,
    blocked_cells: usize,
    straight_corridor_cells: usize,
    branch_cells: usize,
    elbow_turn_cells: usize,
    dead_end_cells: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopologyKind {
    StraightCorridor,
    Branch,
    ElbowTurn,
    DeadEnd,
}

#[derive(Debug, Clone, Copy)]
struct BaselineResults<'a> {
    bfs: &'a condor::SearchResult,
    astar: &'a condor::SearchResult,
    rsr: &'a condor::SearchResult,
}

fn analyze_topology(grid: &condor::Grid) -> TopologySummary {
    let mut summary = TopologySummary::default();

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if !grid.is_walkable(point) {
                summary.blocked_cells += 1;
                continue;
            }

            summary.walkable_cells += 1;
            match classify_topology_kind(grid, point) {
                TopologyKind::StraightCorridor => summary.straight_corridor_cells += 1,
                TopologyKind::Branch => summary.branch_cells += 1,
                TopologyKind::ElbowTurn => summary.elbow_turn_cells += 1,
                TopologyKind::DeadEnd => summary.dead_end_cells += 1,
            }
        }
    }

    summary
}

fn classify_topology_kind(grid: &condor::Grid, point: Point) -> TopologyKind {
    let neighbors = [
        point.x > 0 && grid.is_walkable(Point::new(point.x - 1, point.y)),
        point.x + 1 < grid.width() && grid.is_walkable(Point::new(point.x + 1, point.y)),
        point.y > 0 && grid.is_walkable(Point::new(point.x, point.y - 1)),
        point.y + 1 < grid.height() && grid.is_walkable(Point::new(point.x, point.y + 1)),
    ];
    let degree = neighbors.iter().filter(|walkable| **walkable).count();

    if degree != 2 {
        return if degree <= 1 {
            TopologyKind::DeadEnd
        } else {
            TopologyKind::Branch
        };
    }

    if neighbors[0] && neighbors[1] || neighbors[2] && neighbors[3] {
        TopologyKind::StraightCorridor
    } else {
        TopologyKind::ElbowTurn
    }
}

fn render_report(
    pack_id: &str,
    format_version: u32,
    scenario: &benchmark_scenario_pack::BenchmarkScenario,
    inspection: &condor::algorithms::jump_point_search::JumpPointSearchInspection,
    baseline_results: BaselineResults<'_>,
    topology: &TopologySummary,
) -> String {
    let diagnostics = inspection.diagnostics;
    let result = inspection
        .result
        .as_ref()
        .expect("benchmark request is valid");
    let bfs = baseline_results
        .bfs
        .as_ref()
        .expect("benchmark request is valid");
    let astar = baseline_results
        .astar
        .as_ref()
        .expect("benchmark request is valid");
    let rsr = baseline_results
        .rsr
        .as_ref()
        .expect("benchmark request is valid");
    let visited_nodes = result.visited_nodes();
    let successful_scan_rate = percent(diagnostics.successful_scans, diagnostics.scan_attempts);
    let blocked_scan_rate = percent(diagnostics.blocked_scans, diagnostics.scan_attempts);
    let accepted_relaxation_rate = percent(
        diagnostics.relaxations_accepted,
        diagnostics.relaxation_attempts,
    );
    let mean_jump_length = ratio(diagnostics.total_jump_length, diagnostics.successful_scans);
    let one_step_stop_share = percent(
        diagnostics.jump_length_1_stops,
        diagnostics.successful_scans,
    );
    let branch_stop_share = percent(diagnostics.branch_stops, diagnostics.successful_scans);
    let elbow_stop_share = percent(diagnostics.elbow_turn_stops, diagnostics.successful_scans);
    let dead_end_stop_share = percent(diagnostics.dead_end_stops, diagnostics.successful_scans);
    let goal_stop_share = percent(diagnostics.goal_stops, diagnostics.successful_scans);
    let pushes_per_visited = ratio(diagnostics.frontier_pushes, visited_nodes);
    let frontier_peak_share = percent(diagnostics.peak_frontier_len, topology.walkable_cells);
    let branch_cell_share = percent(topology.branch_cells, topology.walkable_cells);
    let straight_corridor_share =
        percent(topology.straight_corridor_cells, topology.walkable_cells);

    format!(
        "# Jump Point Search Diagnostics\n\n\
Pack: `{pack_id}` (format `{format_version}`)\n\
Scenario: `{scenario_id}`\n\
Benchmark id: `{benchmark_id}`\n\
Family: `{family}`\n\
Slice: `{slice}`\n\
Dimensions: `{width}x{height}`\n\
Movement model: `{movement_model}`\n\
Cost model: `{cost_model}`\n\
Benchmark reason: `{benchmark_reason}`\n\
\n\
## Search outcome\n\n\
- Result found: `{result_found}`\n\
- Path cost: `{path_cost}`\n\
- JPS visited nodes: `{jps_visited}`\n\
- BFS visited nodes: `{bfs_visited}`\n\
- A* visited nodes: `{astar_visited}`\n\
- RSR visited nodes: `{rsr_visited}`\n\
\n\
## Scan diagnostics\n\n\
- Frontier pushes: `{frontier_pushes}`\n\
- Frontier pops: `{frontier_pops}`\n\
- Stale pops skipped: `{stale_pops_skipped}`\n\
- Peak frontier length: `{peak_frontier_len}`\n\
- Scan attempts: `{scan_attempts}`\n\
- Successful scans: `{successful_scans}`\n\
- Blocked scans: `{blocked_scans}`\n\
- Relaxation attempts: `{relaxation_attempts}`\n\
- Relaxations accepted: `{relaxations_accepted}`\n\
- Total jump length: `{total_jump_length}`\n\
- Max jump length: `{max_jump_length}`\n\
- One-step stops: `{jump_length_1_stops}`\n\
- Jump length 2-4 stops: `{jump_length_2_to_4_stops}`\n\
- Jump length 5+ stops: `{jump_length_5_plus_stops}`\n\
- Goal stops: `{goal_stops}`\n\
- Branch stops: `{branch_stops}`\n\
- Elbow-turn stops: `{elbow_turn_stops}`\n\
- Dead-end stops: `{dead_end_stops}`\n\
\n\
## Derived ratios\n\n\
- Successful-scan rate: `{successful_scan_rate:.2}%`\n\
- Blocked-scan rate: `{blocked_scan_rate:.2}%`\n\
- Accepted-relaxation rate: `{accepted_relaxation_rate:.2}%`\n\
- Mean jump length on successful scans: `{mean_jump_length:.2}`\n\
- One-step stop share: `{one_step_stop_share:.2}%`\n\
- Branch-stop share: `{branch_stop_share:.2}%`\n\
- Elbow-stop share: `{elbow_stop_share:.2}%`\n\
- Dead-end-stop share: `{dead_end_stop_share:.2}%`\n\
- Goal-stop share: `{goal_stop_share:.2}%`\n\
- Frontier pushes per visited node: `{pushes_per_visited:.2}`\n\
- Peak frontier share of walkable cells: `{frontier_peak_share:.2}%`\n\
\n\
## Grid topology\n\n\
- Walkable cells: `{walkable_cells}`\n\
- Blocked cells: `{blocked_cells}`\n\
- Straight corridor cells: `{straight_corridor_cells}`\n\
- Branch cells: `{branch_cells}`\n\
- Elbow-turn cells: `{elbow_turn_cells}`\n\
- Dead-end cells: `{dead_end_cells}`\n\
- Straight-corridor share of walkable cells: `{straight_corridor_share:.2}%`\n\
- Branch-cell share of walkable cells: `{branch_cell_share:.2}%`\n",
        pack_id = pack_id,
        format_version = format_version,
        scenario_id = scenario.scenario_id,
        benchmark_id = scenario.benchmark_id("jump-point-search"),
        family = scenario.family,
        slice = scenario.slice,
        width = scenario.width,
        height = scenario.height,
        movement_model = scenario.movement_model,
        cost_model = scenario.cost_model,
        benchmark_reason = scenario.benchmark_reason,
        result_found = result.is_found(),
        path_cost = result
            .cost()
            .map_or_else(|| "none".to_string(), |cost| cost.to_string()),
        jps_visited = visited_nodes,
        bfs_visited = bfs.visited_nodes(),
        astar_visited = astar.visited_nodes(),
        rsr_visited = rsr.visited_nodes(),
        frontier_pushes = diagnostics.frontier_pushes,
        frontier_pops = diagnostics.frontier_pops,
        stale_pops_skipped = diagnostics.stale_pops_skipped,
        peak_frontier_len = diagnostics.peak_frontier_len,
        scan_attempts = diagnostics.scan_attempts,
        successful_scans = diagnostics.successful_scans,
        blocked_scans = diagnostics.blocked_scans,
        relaxation_attempts = diagnostics.relaxation_attempts,
        relaxations_accepted = diagnostics.relaxations_accepted,
        total_jump_length = diagnostics.total_jump_length,
        max_jump_length = diagnostics.max_jump_length,
        jump_length_1_stops = diagnostics.jump_length_1_stops,
        jump_length_2_to_4_stops = diagnostics.jump_length_2_to_4_stops,
        jump_length_5_plus_stops = diagnostics.jump_length_5_plus_stops,
        goal_stops = diagnostics.goal_stops,
        branch_stops = diagnostics.branch_stops,
        elbow_turn_stops = diagnostics.elbow_turn_stops,
        dead_end_stops = diagnostics.dead_end_stops,
        successful_scan_rate = successful_scan_rate,
        blocked_scan_rate = blocked_scan_rate,
        accepted_relaxation_rate = accepted_relaxation_rate,
        mean_jump_length = mean_jump_length,
        one_step_stop_share = one_step_stop_share,
        branch_stop_share = branch_stop_share,
        elbow_stop_share = elbow_stop_share,
        dead_end_stop_share = dead_end_stop_share,
        goal_stop_share = goal_stop_share,
        pushes_per_visited = pushes_per_visited,
        frontier_peak_share = frontier_peak_share,
        walkable_cells = topology.walkable_cells,
        blocked_cells = topology.blocked_cells,
        straight_corridor_cells = topology.straight_corridor_cells,
        branch_cells = topology.branch_cells,
        elbow_turn_cells = topology.elbow_turn_cells,
        dead_end_cells = topology.dead_end_cells,
        straight_corridor_share = straight_corridor_share,
        branch_cell_share = branch_cell_share,
    )
}

fn ratio(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        return 0.0;
    }

    numerator as f64 / denominator as f64
}

fn percent(numerator: usize, denominator: usize) -> f64 {
    ratio(numerator, denominator) * 100.0
}

fn write_output(path: &Path, markdown: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, markdown)?;
    Ok(())
}
