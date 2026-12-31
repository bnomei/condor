//! Compare A* and Dijkstra paths on a weighted grid in a Markdown report.
//! Both weighted benchmark reports must contain timings for the selected
//! scenario (default `weighted-warehouse-lanes-24x18`). Pass an output path
//! after the scenario ID to override the default under `target/condor/inspections/`.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor::{AStar, Dijkstra, Grid, Pathfinder, Point, SearchResult};
use condor_bench::{
    benchmark_report_support::load_report,
    output::{report_output_path, supporting_output_path},
};
use condor_harness::benchmark_scenario_pack;

const DEFAULT_SCENARIO_ID: &str = "weighted-warehouse-lanes-24x18";

fn main() -> Result<(), Box<dyn Error>> {
    let pack = benchmark_scenario_pack::load_weighted_scenario_pack()?;
    let (scenario_id, output_path) = scenario_and_output_path_from_args();
    let scenario = pack
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == scenario_id)
        .ok_or_else(|| {
            format!(
                "unknown weighted scenario '{scenario_id}'; available ids: {}",
                pack.scenarios
                    .iter()
                    .map(|scenario| scenario.scenario_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    let astar_inspection = AStar.inspect(&scenario.grid, scenario.request);
    let dijkstra_result = Dijkstra.search(&scenario.grid, scenario.request);
    let astar_timing = load_scenario_timing(
        &report_output_path("astar-weighted-benchmark-pack-v0-alpha"),
        &scenario.scenario_id,
    )?;
    let dijkstra_timing = load_scenario_timing(
        &report_output_path("dijkstra-weighted-benchmark-pack-v0-alpha"),
        &scenario.scenario_id,
    )?;
    let grid_stats = analyze_grid(&scenario.grid);
    let markdown = render_report(ReportContext {
        pack_id: &pack.pack_id,
        format_version: pack.format_version,
        scenario,
        astar_inspection: &astar_inspection,
        dijkstra_result: &dijkstra_result,
        astar_timing,
        dijkstra_timing,
        grid_stats,
    });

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
                "usage: cargo run --example inspect_weighted_astar -- [scenario-id] [output-path]"
            );
            std::process::exit(2);
        }
    }
}

fn default_output_path(scenario_id: &str) -> PathBuf {
    supporting_output_path(
        "inspections",
        format!(
            "weighted-astar-{}-diagnostics.md",
            scenario_id.replace('/', "-")
        ),
    )
}

#[derive(Debug, Clone, Copy)]
struct ScenarioTiming {
    slope_ns: f64,
    visited_nodes: usize,
}

fn load_scenario_timing(path: &Path, scenario_id: &str) -> Result<ScenarioTiming, Box<dyn Error>> {
    let report = load_report(path)?;
    let scenario = report
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == scenario_id)
        .ok_or_else(|| {
            format!(
                "scenario '{scenario_id}' missing from report '{}'",
                path.display()
            )
        })?;

    Ok(ScenarioTiming {
        slope_ns: scenario.slope_point_estimate_ns(),
        visited_nodes: scenario.visited_nodes,
    })
}

#[derive(Debug, Clone, Copy)]
struct GridStats {
    walkable_cells: usize,
    blocked_cells: usize,
    weighted_cells: usize,
    max_cell_cost: usize,
    weighted_cost_sum: usize,
}

fn analyze_grid(grid: &Grid) -> GridStats {
    let mut walkable_cells = 0usize;
    let mut weighted_cells = 0usize;
    let mut max_cell_cost = 1usize;
    let mut weighted_cost_sum = 0usize;

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if !grid.is_walkable(point) {
                continue;
            }

            walkable_cells += 1;
            let cell_cost = grid
                .traversal_cost(point)
                .expect("walkable cells must have traversal cost");
            max_cell_cost = max_cell_cost.max(cell_cost);
            if cell_cost > 1 {
                weighted_cells += 1;
                weighted_cost_sum += cell_cost;
            }
        }
    }

    GridStats {
        walkable_cells,
        blocked_cells: grid.cell_count() - walkable_cells,
        weighted_cells,
        max_cell_cost,
        weighted_cost_sum,
    }
}

#[derive(Debug, Clone, Copy)]
struct PathCostProfile {
    steps: usize,
    weighted_steps: usize,
    max_step_cost: usize,
    total_cost: usize,
}

fn profile_path(grid: &Grid, result: &SearchResult) -> Option<PathCostProfile> {
    let path = result.as_ref().ok()?.path()?;
    let mut weighted_steps = 0usize;
    let mut max_step_cost = 1usize;

    for &point in path.steps().iter().skip(1) {
        let step_cost = grid
            .traversal_cost(point)
            .expect("path steps after the start must be walkable");
        max_step_cost = max_step_cost.max(step_cost);
        if step_cost > 1 {
            weighted_steps += 1;
        }
    }

    Some(PathCostProfile {
        steps: path.len().saturating_sub(1),
        weighted_steps,
        max_step_cost,
        total_cost: path.cost(),
    })
}

struct ReportContext<'a> {
    pack_id: &'a str,
    format_version: u32,
    scenario: &'a benchmark_scenario_pack::BenchmarkScenario,
    astar_inspection: &'a condor::algorithms::astar::AStarInspection,
    dijkstra_result: &'a SearchResult,
    astar_timing: ScenarioTiming,
    dijkstra_timing: ScenarioTiming,
    grid_stats: GridStats,
}

fn render_report(context: ReportContext<'_>) -> String {
    let ReportContext {
        pack_id,
        format_version,
        scenario,
        astar_inspection,
        dijkstra_result,
        astar_timing,
        dijkstra_timing,
        grid_stats,
    } = context;

    let diagnostics = astar_inspection.diagnostics;
    let astar_result = &astar_inspection.result;
    let astar_profile = profile_path(&scenario.grid, astar_result);
    let dijkstra_profile = profile_path(&scenario.grid, dijkstra_result);
    let weighted_cell_share = percent(grid_stats.weighted_cells, grid_stats.walkable_cells);
    let mean_weighted_cell_cost = ratio(grid_stats.weighted_cost_sum, grid_stats.weighted_cells);
    let stale_pop_rate = percent(diagnostics.stale_pops_skipped, diagnostics.frontier_pops);
    let accepted_relaxation_rate = percent(
        diagnostics.relaxations_accepted,
        diagnostics.relaxation_attempts,
    );
    let pushes_per_visited = ratio(
        diagnostics.frontier_pushes,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let frontier_peak_share = percent(diagnostics.peak_frontier_len, grid_stats.walkable_cells);
    let goal_cost_plateau_share = percent(
        diagnostics.goal_cost_plateau_pops,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let goal_first_discovery_visited_nodes = diagnostics
        .goal_first_discovery_visited_nodes
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let goal_first_discovery_path_cost = diagnostics
        .goal_first_discovery_path_cost
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let goal_first_discovery_frontier_len = diagnostics
        .goal_first_discovery_frontier_len
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let goal_first_discovery_frontier_below_goal_cost = diagnostics
        .goal_first_discovery_frontier_below_goal_cost
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let goal_first_discovery_frontier_at_goal_cost = diagnostics
        .goal_first_discovery_frontier_at_goal_cost
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let goal_first_discovery_frontier_above_goal_cost = diagnostics
        .goal_first_discovery_frontier_above_goal_cost
        .map_or_else(|| "n/a".to_string(), |value| value.to_string());
    let visited_before_goal_discovery_share = percent(
        diagnostics.visited_nodes_before_goal_discovery,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let visited_after_goal_discovery_share = percent(
        diagnostics.visited_nodes_after_goal_discovery,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let stale_pop_rate_before_goal_discovery = percent(
        diagnostics.stale_pops_before_goal_discovery,
        diagnostics.frontier_pops,
    );
    let stale_pop_rate_after_goal_discovery = percent(
        diagnostics.stale_pops_after_goal_discovery,
        diagnostics.frontier_pops,
    );
    let phase_local_stale_pop_rate_after_goal_discovery = percent(
        diagnostics.stale_pops_after_goal_discovery,
        diagnostics.visited_nodes_after_goal_discovery
            + diagnostics.stale_pops_after_goal_discovery,
    );
    let heuristic_slack_mean_before_goal_discovery = ratio(
        diagnostics.heuristic_slack_sum_before_goal_discovery,
        diagnostics.visited_nodes_before_goal_discovery,
    );
    let heuristic_slack_mean_after_goal_discovery = ratio(
        diagnostics.heuristic_slack_sum_after_goal_discovery,
        diagnostics.visited_nodes_after_goal_discovery,
    );
    let heuristic_slack_mean = ratio(
        diagnostics.heuristic_slack_sum,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let heuristic_slack_zero_share = percent(
        diagnostics.heuristic_slack_zero_pops,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let heuristic_slack_1_to_4_share = percent(
        diagnostics.heuristic_slack_1_to_4_pops,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let heuristic_slack_5_to_16_share = percent(
        diagnostics.heuristic_slack_5_to_16_pops,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let heuristic_slack_17_plus_share = percent(
        diagnostics.heuristic_slack_17_plus_pops,
        astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
    );
    let post_goal_visited_below_goal_cost_share = percent(
        diagnostics.visited_nodes_after_goal_discovery_below_goal_cost,
        diagnostics.visited_nodes_after_goal_discovery,
    );
    let post_goal_visited_at_goal_cost_share = percent(
        diagnostics.visited_nodes_after_goal_discovery_at_goal_cost,
        diagnostics.visited_nodes_after_goal_discovery,
    );
    let post_goal_visited_above_goal_cost_share = percent(
        diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
        diagnostics.visited_nodes_after_goal_discovery,
    );
    let post_goal_stale_below_goal_cost_share = percent(
        diagnostics.stale_pops_after_goal_discovery_below_goal_cost,
        diagnostics.stale_pops_after_goal_discovery,
    );
    let post_goal_stale_at_goal_cost_share = percent(
        diagnostics.stale_pops_after_goal_discovery_at_goal_cost,
        diagnostics.stale_pops_after_goal_discovery,
    );
    let post_goal_stale_above_goal_cost_share = percent(
        diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
        diagnostics.stale_pops_after_goal_discovery,
    );
    let post_goal_accepted_relaxation_rate = percent(
        diagnostics.relaxations_accepted_after_goal_discovery,
        diagnostics.relaxation_attempts_after_goal_discovery,
    );
    let post_goal_relaxations_per_visited = ratio(
        diagnostics.relaxations_accepted_after_goal_discovery,
        diagnostics.visited_nodes_after_goal_discovery,
    );
    let post_goal_regrowth_ratio =
        diagnostics
            .goal_first_discovery_frontier_len
            .map_or(0.0, |frontier_len| {
                ratio(
                    diagnostics.relaxations_accepted_after_goal_discovery,
                    frontier_len,
                )
            });
    let post_goal_regrowth_first_touch_share = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
        diagnostics.relaxations_accepted_after_goal_discovery,
    );
    let post_goal_regrowth_improved_share = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_improved,
        diagnostics.relaxations_accepted_after_goal_discovery,
    );
    let first_touch_post_goal_slack_share_zero = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_zero,
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
    );
    let first_touch_post_goal_slack_share_1_to_4 = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4,
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
    );
    let first_touch_post_goal_slack_share_5_to_16 = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16,
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
    );
    let first_touch_post_goal_slack_share_17_plus = percent(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
    );
    let first_touch_post_goal_slack_mean = ratio(
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_sum,
        diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
    );
    let astar_ns_per_visited = ratio_f64(astar_timing.slope_ns, astar_timing.visited_nodes);
    let dijkstra_ns_per_visited =
        ratio_f64(dijkstra_timing.slope_ns, dijkstra_timing.visited_nodes);
    let map_render = render_overlay_map(&scenario.grid, astar_result, dijkstra_result);

    format!(
        "# Weighted A* Diagnostics\n\n\
Pack: `{pack_id}` (format `{format_version}`)\n\
Scenario: `{scenario_id}`\n\
Benchmark id: `{benchmark_id}`\n\
Family: `{family}`\n\
Slice: `{slice}`\n\
Dimensions: `{width}x{height}`\n\
Movement model: `{movement_model}`\n\
Cost model: `{cost_model}`\n\
Benchmark reason: `{benchmark_reason}`\n\
Walkable cells: `{walkable_cells}`\n\
Blocked cells: `{blocked_cells}`\n\
Weighted cells: `{weighted_cells}` ({weighted_cell_share:.2}%)\n\
Mean weighted cell cost: `{mean_weighted_cell_cost:.2}`\n\
Max cell cost: `{max_cell_cost}`\n\
\n\
## Benchmark summary\n\n\
- `AStar` slope: `{astar_slope_us:.2} us`\n\
- `Dijkstra` slope: `{dijkstra_slope_us:.2} us`\n\
- Runtime delta (`AStar - Dijkstra`): `{runtime_delta_us:+.2} us`\n\
- `AStar` ns per visited node: `{astar_ns_per_visited:.2}`\n\
- `Dijkstra` ns per visited node: `{dijkstra_ns_per_visited:.2}`\n\
\n\
## Search outcome\n\n\
- `AStar` result found: `{astar_found}`\n\
- `Dijkstra` result found: `{dijkstra_found}`\n\
- `AStar` path cost: `{astar_path_cost}`\n\
- `Dijkstra` path cost: `{dijkstra_path_cost}`\n\
- `AStar` visited nodes: `{astar_visited}`\n\
- `Dijkstra` visited nodes: `{dijkstra_visited}`\n\
\n\
## Path profile\n\n\
- `AStar` steps / weighted steps / max step cost: `{astar_steps}` / `{astar_weighted_steps}` / `{astar_max_step_cost}`\n\
- `Dijkstra` steps / weighted steps / max step cost: `{dijkstra_steps}` / `{dijkstra_weighted_steps}` / `{dijkstra_max_step_cost}`\n\
\n\
## A* frontier diagnostics\n\n\
- Frontier pushes: `{frontier_pushes}`\n\
- Frontier pops: `{frontier_pops}`\n\
- Stale pops skipped: `{stale_pops_skipped}`\n\
- Peak frontier length: `{peak_frontier_len}`\n\
- Relaxation attempts: `{relaxation_attempts}`\n\
- Relaxations accepted: `{relaxations_accepted}`\n\
- Distinct popped `f` levels: `{distinct_estimated_total_costs_popped}`\n\
- Longest same-`f` pop run: `{max_equal_f_pop_run}`\n\
- Goal-cost plateau pops: `{goal_cost_plateau_pops}`\n\
\n\
## Goal-discovery phases\n\n\
- First goal discovered after visited nodes: `{goal_first_discovery_visited_nodes}`\n\
- First goal discovery path cost: `{goal_first_discovery_path_cost}`\n\
- Frontier length at first goal discovery: `{goal_first_discovery_frontier_len}`\n\
- Frontier bands below / at / above first goal cost: `{goal_first_discovery_frontier_below_goal_cost}` / `{goal_first_discovery_frontier_at_goal_cost}` / `{goal_first_discovery_frontier_above_goal_cost}`\n\
- Visited nodes before / after goal discovery: `{visited_nodes_before_goal_discovery}` / `{visited_nodes_after_goal_discovery}`\n\
- Stale pops before / after goal discovery: `{stale_pops_before_goal_discovery}` / `{stale_pops_after_goal_discovery}`\n\
- Mean heuristic slack before / after goal discovery: `{heuristic_slack_mean_before_goal_discovery:.2}` / `{heuristic_slack_mean_after_goal_discovery:.2}`\n\
\n\
## Post-goal ordering surface\n\n\
- Post-goal visited nodes below / at / above first goal cost: `{post_goal_visited_below_goal_cost}` / `{post_goal_visited_at_goal_cost}` / `{post_goal_visited_above_goal_cost}`\n\
- Post-goal stale pops below / at / above first goal cost: `{post_goal_stale_below_goal_cost}` / `{post_goal_stale_at_goal_cost}` / `{post_goal_stale_above_goal_cost}`\n\
\n\
## Post-goal regrowth\n\n\
- Relaxation attempts after goal discovery: `{relaxation_attempts_after_goal_discovery}`\n\
- Accepted relaxations after goal discovery: `{relaxations_accepted_after_goal_discovery}`\n\
- Accepted post-goal first-touch discoveries: `{relaxations_accepted_after_goal_discovery_first_touch}`\n\
- Accepted post-goal improvement churn: `{relaxations_accepted_after_goal_discovery_improved}`\n\
- Accepted post-goal relaxations per post-goal visited node: `{post_goal_relaxations_per_visited:.2}`\n\
- Accepted post-goal regrowth ratio vs frontier-at-discovery: `{post_goal_regrowth_ratio:.2}`\n\
- First-touch post-goal slack zero / 1-4 / 5-16 / 17+: `{relaxations_accepted_after_goal_discovery_first_touch_slack_zero}` / `{relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4}` / `{relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16}` / `{relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus}`\n\
- First-touch post-goal mean / max slack: `{first_touch_post_goal_slack_mean:.2}` / `{relaxations_accepted_after_goal_discovery_first_touch_max_slack}`\n\
\n\
## Derived ratios\n\n\
- Stale-pop rate: `{stale_pop_rate:.2}%`\n\
- Stale-pop rate before / after goal discovery: `{stale_pop_rate_before_goal_discovery:.2}%` / `{stale_pop_rate_after_goal_discovery:.2}%`\n\
- Phase-local stale-pop rate after goal discovery: `{phase_local_stale_pop_rate_after_goal_discovery:.2}%`\n\
- Accepted-relaxation rate: `{accepted_relaxation_rate:.2}%`\n\
- Accepted-relaxation rate after goal discovery: `{post_goal_accepted_relaxation_rate:.2}%`\n\
- Frontier pushes per visited node: `{pushes_per_visited:.2}`\n\
- Peak frontier share of walkable cells: `{frontier_peak_share:.2}%`\n\
- Goal-cost plateau share of visited nodes: `{goal_cost_plateau_share:.2}%`\n\
- Visited-node share before / after goal discovery: `{visited_before_goal_discovery_share:.2}%` / `{visited_after_goal_discovery_share:.2}%`\n\
- Post-goal visited share below / at / above first goal cost: `{post_goal_visited_below_goal_cost_share:.2}%` / `{post_goal_visited_at_goal_cost_share:.2}%` / `{post_goal_visited_above_goal_cost_share:.2}%`\n\
- Post-goal stale share below / at / above first goal cost: `{post_goal_stale_below_goal_cost_share:.2}%` / `{post_goal_stale_at_goal_cost_share:.2}%` / `{post_goal_stale_above_goal_cost_share:.2}%`\n\
- Post-goal regrowth share first-touch / improved: `{post_goal_regrowth_first_touch_share:.2}%` / `{post_goal_regrowth_improved_share:.2}%`\n\
- First-touch post-goal slack share zero / 1-4 / 5-16 / 17+: `{first_touch_post_goal_slack_share_zero:.2}%` / `{first_touch_post_goal_slack_share_1_to_4:.2}%` / `{first_touch_post_goal_slack_share_5_to_16:.2}%` / `{first_touch_post_goal_slack_share_17_plus:.2}%`\n\
- Mean heuristic slack: `{heuristic_slack_mean:.2}`\n\
- Zero-slack share: `{heuristic_slack_zero_share:.2}%`\n\
- Slack 1-4 share: `{heuristic_slack_1_to_4_share:.2}%`\n\
- Slack 5-16 share: `{heuristic_slack_5_to_16_share:.2}%`\n\
- Slack 17+ share: `{heuristic_slack_17_plus_share:.2}%`\n\
\n\
## Heuristic slack diagnostics\n\n\
- Zero-slack pops: `{heuristic_slack_zero_pops}`\n\
- Slack 1-4 pops: `{heuristic_slack_1_to_4_pops}`\n\
- Slack 5-16 pops: `{heuristic_slack_5_to_16_pops}`\n\
- Slack 17+ pops: `{heuristic_slack_17_plus_pops}`\n\
- Max heuristic slack: `{max_heuristic_slack}`\n\
\n\
## Map overlay\n\n\
Legend: `S` start, `G` goal, `#` blocked, `.` cost-1 open cell, digits mark weighted cells, `*` shared path cells, `a` A*-only path cells, `d` Dijkstra-only path cells.\n\n\
```text\n\
{map_render}\n\
```\n",
        pack_id = pack_id,
        format_version = format_version,
        scenario_id = scenario.scenario_id,
        benchmark_id = scenario.benchmark_id("astar"),
        family = scenario.family,
        slice = scenario.slice,
        width = scenario.width,
        height = scenario.height,
        movement_model = scenario.movement_model,
        cost_model = scenario.cost_model,
        benchmark_reason = scenario.benchmark_reason,
        walkable_cells = grid_stats.walkable_cells,
        blocked_cells = grid_stats.blocked_cells,
        weighted_cells = grid_stats.weighted_cells,
        weighted_cell_share = weighted_cell_share,
        mean_weighted_cell_cost = mean_weighted_cell_cost,
        max_cell_cost = grid_stats.max_cell_cost,
        astar_slope_us = astar_timing.slope_ns / 1_000.0,
        dijkstra_slope_us = dijkstra_timing.slope_ns / 1_000.0,
        runtime_delta_us = (astar_timing.slope_ns - dijkstra_timing.slope_ns) / 1_000.0,
        astar_ns_per_visited = astar_ns_per_visited,
        dijkstra_ns_per_visited = dijkstra_ns_per_visited,
        astar_found = astar_result.as_ref().expect("valid A* request").is_found(),
        dijkstra_found = dijkstra_result
            .as_ref()
            .expect("valid Dijkstra request")
            .is_found(),
        astar_path_cost = astar_profile.map_or_else(
            || "none".to_string(),
            |profile| { profile.total_cost.to_string() }
        ),
        dijkstra_path_cost = dijkstra_profile.map_or_else(
            || "none".to_string(),
            |profile| { profile.total_cost.to_string() }
        ),
        astar_visited = astar_result
            .as_ref()
            .expect("valid A* request")
            .stats()
            .visited_nodes,
        dijkstra_visited = dijkstra_result
            .as_ref()
            .expect("valid Dijkstra request")
            .stats()
            .visited_nodes,
        astar_steps = astar_profile.map_or(0, |profile| profile.steps),
        astar_weighted_steps = astar_profile.map_or(0, |profile| profile.weighted_steps),
        astar_max_step_cost = astar_profile.map_or(0, |profile| profile.max_step_cost),
        dijkstra_steps = dijkstra_profile.map_or(0, |profile| profile.steps),
        dijkstra_weighted_steps = dijkstra_profile.map_or(0, |profile| profile.weighted_steps),
        dijkstra_max_step_cost = dijkstra_profile.map_or(0, |profile| profile.max_step_cost),
        frontier_pushes = diagnostics.frontier_pushes,
        frontier_pops = diagnostics.frontier_pops,
        stale_pops_skipped = diagnostics.stale_pops_skipped,
        peak_frontier_len = diagnostics.peak_frontier_len,
        relaxation_attempts = diagnostics.relaxation_attempts,
        relaxations_accepted = diagnostics.relaxations_accepted,
        distinct_estimated_total_costs_popped = diagnostics.distinct_estimated_total_costs_popped,
        max_equal_f_pop_run = diagnostics.max_equal_f_pop_run,
        goal_cost_plateau_pops = diagnostics.goal_cost_plateau_pops,
        goal_first_discovery_visited_nodes = goal_first_discovery_visited_nodes,
        goal_first_discovery_path_cost = goal_first_discovery_path_cost,
        goal_first_discovery_frontier_len = goal_first_discovery_frontier_len,
        goal_first_discovery_frontier_below_goal_cost =
            goal_first_discovery_frontier_below_goal_cost,
        goal_first_discovery_frontier_at_goal_cost = goal_first_discovery_frontier_at_goal_cost,
        goal_first_discovery_frontier_above_goal_cost =
            goal_first_discovery_frontier_above_goal_cost,
        visited_nodes_before_goal_discovery = diagnostics.visited_nodes_before_goal_discovery,
        visited_nodes_after_goal_discovery = diagnostics.visited_nodes_after_goal_discovery,
        stale_pops_before_goal_discovery = diagnostics.stale_pops_before_goal_discovery,
        stale_pops_after_goal_discovery = diagnostics.stale_pops_after_goal_discovery,
        post_goal_visited_below_goal_cost =
            diagnostics.visited_nodes_after_goal_discovery_below_goal_cost,
        post_goal_visited_at_goal_cost =
            diagnostics.visited_nodes_after_goal_discovery_at_goal_cost,
        post_goal_visited_above_goal_cost =
            diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
        post_goal_stale_below_goal_cost =
            diagnostics.stale_pops_after_goal_discovery_below_goal_cost,
        post_goal_stale_at_goal_cost = diagnostics.stale_pops_after_goal_discovery_at_goal_cost,
        post_goal_stale_above_goal_cost =
            diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
        relaxation_attempts_after_goal_discovery =
            diagnostics.relaxation_attempts_after_goal_discovery,
        relaxations_accepted_after_goal_discovery =
            diagnostics.relaxations_accepted_after_goal_discovery,
        relaxations_accepted_after_goal_discovery_first_touch =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch,
        relaxations_accepted_after_goal_discovery_improved =
            diagnostics.relaxations_accepted_after_goal_discovery_improved,
        post_goal_relaxations_per_visited = post_goal_relaxations_per_visited,
        post_goal_regrowth_ratio = post_goal_regrowth_ratio,
        relaxations_accepted_after_goal_discovery_first_touch_slack_zero =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_zero,
        relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4 =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4,
        relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16 =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16,
        relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
        first_touch_post_goal_slack_mean = first_touch_post_goal_slack_mean,
        relaxations_accepted_after_goal_discovery_first_touch_max_slack =
            diagnostics.relaxations_accepted_after_goal_discovery_first_touch_max_slack,
        heuristic_slack_mean_before_goal_discovery = heuristic_slack_mean_before_goal_discovery,
        heuristic_slack_mean_after_goal_discovery = heuristic_slack_mean_after_goal_discovery,
        stale_pop_rate = stale_pop_rate,
        stale_pop_rate_before_goal_discovery = stale_pop_rate_before_goal_discovery,
        stale_pop_rate_after_goal_discovery = stale_pop_rate_after_goal_discovery,
        phase_local_stale_pop_rate_after_goal_discovery =
            phase_local_stale_pop_rate_after_goal_discovery,
        accepted_relaxation_rate = accepted_relaxation_rate,
        post_goal_accepted_relaxation_rate = post_goal_accepted_relaxation_rate,
        pushes_per_visited = pushes_per_visited,
        frontier_peak_share = frontier_peak_share,
        goal_cost_plateau_share = goal_cost_plateau_share,
        visited_before_goal_discovery_share = visited_before_goal_discovery_share,
        visited_after_goal_discovery_share = visited_after_goal_discovery_share,
        post_goal_visited_below_goal_cost_share = post_goal_visited_below_goal_cost_share,
        post_goal_visited_at_goal_cost_share = post_goal_visited_at_goal_cost_share,
        post_goal_visited_above_goal_cost_share = post_goal_visited_above_goal_cost_share,
        post_goal_stale_below_goal_cost_share = post_goal_stale_below_goal_cost_share,
        post_goal_stale_at_goal_cost_share = post_goal_stale_at_goal_cost_share,
        post_goal_stale_above_goal_cost_share = post_goal_stale_above_goal_cost_share,
        post_goal_regrowth_first_touch_share = post_goal_regrowth_first_touch_share,
        post_goal_regrowth_improved_share = post_goal_regrowth_improved_share,
        first_touch_post_goal_slack_share_zero = first_touch_post_goal_slack_share_zero,
        first_touch_post_goal_slack_share_1_to_4 = first_touch_post_goal_slack_share_1_to_4,
        first_touch_post_goal_slack_share_5_to_16 = first_touch_post_goal_slack_share_5_to_16,
        first_touch_post_goal_slack_share_17_plus = first_touch_post_goal_slack_share_17_plus,
        heuristic_slack_mean = heuristic_slack_mean,
        heuristic_slack_zero_share = heuristic_slack_zero_share,
        heuristic_slack_1_to_4_share = heuristic_slack_1_to_4_share,
        heuristic_slack_5_to_16_share = heuristic_slack_5_to_16_share,
        heuristic_slack_17_plus_share = heuristic_slack_17_plus_share,
        heuristic_slack_zero_pops = diagnostics.heuristic_slack_zero_pops,
        heuristic_slack_1_to_4_pops = diagnostics.heuristic_slack_1_to_4_pops,
        heuristic_slack_5_to_16_pops = diagnostics.heuristic_slack_5_to_16_pops,
        heuristic_slack_17_plus_pops = diagnostics.heuristic_slack_17_plus_pops,
        max_heuristic_slack = diagnostics.max_heuristic_slack,
        map_render = map_render,
    )
}

fn render_overlay_map(
    grid: &Grid,
    astar_result: &SearchResult,
    dijkstra_result: &SearchResult,
) -> String {
    let mut rows = vec![vec!['.'; grid.width()]; grid.height()];

    for (y, row) in rows.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let point = Point::new(x, y);
            *cell = if !grid.is_walkable(point) {
                '#'
            } else {
                let cost = grid
                    .traversal_cost(point)
                    .expect("walkable cells must have traversal cost");
                if cost == 1 {
                    '.'
                } else {
                    char::from_digit(cost.min(9) as u32, 10).unwrap_or('+')
                }
            };
        }
    }

    overlay_path(&mut rows, astar_result, 'a');
    overlay_path(&mut rows, dijkstra_result, 'd');

    let start = astar_result
        .as_ref()
        .ok()
        .and_then(|outcome| outcome.path())
        .and_then(|path| path.steps().first().copied())
        .or_else(|| {
            dijkstra_result
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.path())
                .and_then(|path| path.steps().first().copied())
        });
    let goal = astar_result
        .as_ref()
        .ok()
        .and_then(|outcome| outcome.path())
        .and_then(|path| path.steps().last().copied())
        .or_else(|| {
            dijkstra_result
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.path())
                .and_then(|path| path.steps().last().copied())
        });

    if let Some(point) = start {
        rows[point.y][point.x] = 'S';
    }
    if let Some(point) = goal {
        rows[point.y][point.x] = 'G';
    }

    rows.into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn overlay_path(rows: &mut [Vec<char>], result: &SearchResult, marker: char) {
    let Some(path) = result.as_ref().ok().and_then(|outcome| outcome.path()) else {
        return;
    };

    for &point in path
        .steps()
        .iter()
        .skip(1)
        .take(path.len().saturating_sub(2))
    {
        let cell = &mut rows[point.y][point.x];
        *cell = match (*cell, marker) {
            ('a', 'd') | ('d', 'a') => '*',
            ('S' | 'G', _) => *cell,
            (_, marker) => marker,
        };
    }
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

fn ratio_f64(numerator: f64, denominator: usize) -> f64 {
    if denominator == 0 {
        return 0.0;
    }

    numerator / denominator as f64
}

fn write_output(path: &Path, markdown: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, markdown)?;
    Ok(())
}
