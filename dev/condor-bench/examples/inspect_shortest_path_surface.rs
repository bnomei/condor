//! Compare one BFS path with the union of all shortest paths on a uniform grid.
//! Pass a reachable scenario ID (default `corpus-rooms-84x60`) and optionally
//! a Markdown output path. Reports default to `target/condor/inspections/`.

use std::{
    collections::VecDeque,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::output::supporting_output_path;
use condor_grid::{Bfs, Grid, JumpPointSearch, Pathfinder, Point};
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

    let bfs_result = Bfs.search(&scenario.grid, scenario.request)?;
    let jps_result = JumpPointSearch.search(&scenario.grid, scenario.request)?;
    let report = analyze_shortest_path_surface(
        &scenario.grid,
        scenario.request.start,
        scenario.request.goal,
        bfs_result.path().expect("bfs path should exist").steps(),
    )
    .ok_or_else(|| {
        format!(
            "scenario '{}' does not have a reachable shortest path surface",
            scenario.scenario_id
        )
    })?;

    let markdown = render_report(
        &pack.pack_id,
        pack.format_version,
        scenario,
        &report,
        bfs_result.visited_nodes(),
        jps_result.visited_nodes(),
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
                "usage: cargo run --example inspect_shortest_path_surface -- [scenario-id] [output-path]"
            );
            std::process::exit(2);
        }
    }
}

fn default_output_path(scenario_id: &str) -> PathBuf {
    supporting_output_path(
        "inspections",
        format!("shortest-path-surface-{}.md", scenario_id.replace('/', "-")),
    )
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct TopologySummary {
    total_cells: usize,
    straight_corridor_cells: usize,
    branch_cells: usize,
    elbow_turn_cells: usize,
    dead_end_cells: usize,
}

impl TopologySummary {
    fn add_point(&mut self, grid: &Grid, point: Point) {
        self.total_cells += 1;
        match classify_topology_kind(grid, point) {
            TopologyKind::StraightCorridor => self.straight_corridor_cells += 1,
            TopologyKind::Branch => self.branch_cells += 1,
            TopologyKind::ElbowTurn => self.elbow_turn_cells += 1,
            TopologyKind::DeadEnd => self.dead_end_cells += 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopologyKind {
    StraightCorridor,
    Branch,
    ElbowTurn,
    DeadEnd,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ShortestPathSurfaceReport {
    walkable_cells: usize,
    optimal_path_cost: usize,
    surface_topology: TopologySummary,
    bfs_path_topology: TopologySummary,
}

fn analyze_shortest_path_surface(
    grid: &Grid,
    start: Point,
    goal: Point,
    bfs_path_steps: &[Point],
) -> Option<ShortestPathSurfaceReport> {
    let distances_from_start = bfs_distances(grid, start)?;
    let distances_from_goal = bfs_distances(grid, goal)?;
    let optimal_path_cost = distances_from_start[index_of(grid, goal)]?;
    let mut report = ShortestPathSurfaceReport {
        walkable_cells: count_walkable_cells(grid),
        optimal_path_cost,
        ..ShortestPathSurfaceReport::default()
    };

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if !grid.is_walkable(point) {
                continue;
            }

            let index = index_of(grid, point);
            let Some(distance_from_start) = distances_from_start[index] else {
                continue;
            };
            let Some(distance_from_goal) = distances_from_goal[index] else {
                continue;
            };

            if distance_from_start + distance_from_goal == optimal_path_cost {
                report.surface_topology.add_point(grid, point);
            }
        }
    }

    for &point in bfs_path_steps {
        report.bfs_path_topology.add_point(grid, point);
    }

    Some(report)
}

fn bfs_distances(grid: &Grid, start: Point) -> Option<Vec<Option<usize>>> {
    if !grid.is_walkable(start) {
        return None;
    }

    let mut distances = vec![None; grid.width() * grid.height()];
    let mut queue = VecDeque::from([start]);
    distances[index_of(grid, start)] = Some(0);

    while let Some(point) = queue.pop_front() {
        let distance = distances[index_of(grid, point)].expect("visited point has a distance");
        for neighbor in grid.neighbors4(point) {
            let neighbor_index = index_of(grid, neighbor);
            if distances[neighbor_index].is_some() {
                continue;
            }

            distances[neighbor_index] = Some(distance + 1);
            queue.push_back(neighbor);
        }
    }

    Some(distances)
}

fn count_walkable_cells(grid: &Grid) -> usize {
    let mut walkable_cells = 0usize;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.is_walkable(Point::new(x, y)) {
                walkable_cells += 1;
            }
        }
    }
    walkable_cells
}

fn index_of(grid: &Grid, point: Point) -> usize {
    (point.y * grid.width()) + point.x
}

fn classify_topology_kind(grid: &Grid, point: Point) -> TopologyKind {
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
    report: &ShortestPathSurfaceReport,
    bfs_visited_nodes: usize,
    jps_visited_nodes: usize,
) -> String {
    let surface_share_of_walkable =
        percent(report.surface_topology.total_cells, report.walkable_cells);
    let surface_branch_share = percent(
        report.surface_topology.branch_cells,
        report.surface_topology.total_cells,
    );
    let surface_straight_share = percent(
        report.surface_topology.straight_corridor_cells,
        report.surface_topology.total_cells,
    );
    let bfs_path_branch_share = percent(
        report.bfs_path_topology.branch_cells,
        report.bfs_path_topology.total_cells,
    );
    let bfs_path_straight_share = percent(
        report.bfs_path_topology.straight_corridor_cells,
        report.bfs_path_topology.total_cells,
    );
    let jps_visited_vs_surface = ratio(jps_visited_nodes, report.surface_topology.total_cells);

    format!(
        "# Shortest Path Surface Topology\n\n\
Pack: `{pack_id}` (format `{format_version}`)\n\
Scenario: `{scenario_id}`\n\
Benchmark path: `{benchmark_path}`\n\
Benchmark id: `{benchmark_id}`\n\
Family: `{family}`\n\
Slice: `{slice}`\n\
Dimensions: `{width}x{height}`\n\
Movement model: `{movement_model}`\n\
Cost model: `{cost_model}`\n\
Benchmark reason: `{benchmark_reason}`\n\
\n\
## Outcome\n\n\
- Optimal path cost: `{optimal_path_cost}`\n\
- Walkable cells: `{walkable_cells}`\n\
- Cells on some shortest path: `{surface_cells}`\n\
- Surface share of walkable cells: `{surface_share_of_walkable:.2}%`\n\
- BFS visited nodes: `{bfs_visited_nodes}`\n\
- JPS visited nodes: `{jps_visited_nodes}`\n\
- JPS visited nodes / shortest-path-surface cells: `{jps_visited_vs_surface:.2}`\n\
\n\
## Any Shortest Path Surface\n\n\
- Straight corridor cells: `{surface_straight_corridor_cells}`\n\
- Branch cells: `{surface_branch_cells}`\n\
- Elbow-turn cells: `{surface_elbow_turn_cells}`\n\
- Dead-end cells: `{surface_dead_end_cells}`\n\
- Branch-cell share on surface: `{surface_branch_share:.2}%`\n\
- Straight-corridor share on surface: `{surface_straight_share:.2}%`\n\
\n\
## One Concrete BFS Shortest Path\n\n\
- BFS path steps: `{bfs_path_steps}`\n\
- Straight corridor steps: `{bfs_path_straight_corridor_cells}`\n\
- Branch steps: `{bfs_path_branch_cells}`\n\
- Elbow-turn steps: `{bfs_path_elbow_turn_cells}`\n\
- Dead-end steps: `{bfs_path_dead_end_cells}`\n\
- Branch-step share on BFS path: `{bfs_path_branch_share:.2}%`\n\
- Straight-corridor step share on BFS path: `{bfs_path_straight_share:.2}%`\n",
        pack_id = pack_id,
        format_version = format_version,
        scenario_id = scenario.scenario_id,
        benchmark_path = scenario.benchmark_path,
        benchmark_id = scenario.benchmark_id("jump-point-search"),
        family = scenario.family,
        slice = scenario.slice,
        width = scenario.width,
        height = scenario.height,
        movement_model = scenario.movement_model,
        cost_model = scenario.cost_model,
        benchmark_reason = scenario.benchmark_reason,
        optimal_path_cost = report.optimal_path_cost,
        walkable_cells = report.walkable_cells,
        surface_cells = report.surface_topology.total_cells,
        surface_share_of_walkable = surface_share_of_walkable,
        bfs_visited_nodes = bfs_visited_nodes,
        jps_visited_nodes = jps_visited_nodes,
        jps_visited_vs_surface = jps_visited_vs_surface,
        surface_straight_corridor_cells = report.surface_topology.straight_corridor_cells,
        surface_branch_cells = report.surface_topology.branch_cells,
        surface_elbow_turn_cells = report.surface_topology.elbow_turn_cells,
        surface_dead_end_cells = report.surface_topology.dead_end_cells,
        surface_branch_share = surface_branch_share,
        surface_straight_share = surface_straight_share,
        bfs_path_steps = report.bfs_path_topology.total_cells,
        bfs_path_straight_corridor_cells = report.bfs_path_topology.straight_corridor_cells,
        bfs_path_branch_cells = report.bfs_path_topology.branch_cells,
        bfs_path_elbow_turn_cells = report.bfs_path_topology.elbow_turn_cells,
        bfs_path_dead_end_cells = report.bfs_path_topology.dead_end_cells,
        bfs_path_branch_share = bfs_path_branch_share,
        bfs_path_straight_share = bfs_path_straight_share,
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
