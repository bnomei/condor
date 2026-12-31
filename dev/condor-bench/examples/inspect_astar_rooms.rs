//! Write A* frontier and heuristic slack diagnostics for one grid scenario.
//! With no arguments, inspect `corpus-rooms-84x60` from the uniform pack.
//! Pass `[pack] scenario-id [output.md]` to override the scenario and the
//! default Markdown destination under `target/condor/inspections/`.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::{
    grid_preprocessing_pack::load_prep_grid_scale_pack, output::supporting_output_path,
};
use condor_grid::{AStar, Bfs, Pathfinder, Point};
use condor_harness::{
    CorpusError,
    benchmark_scenario_pack::{self, BenchmarkScenarioPack, ScenarioPackKind},
};

const DEFAULT_SCENARIO_ID: &str = "corpus-rooms-84x60";

#[derive(Clone, Copy)]
enum ScenarioPackSelection {
    Harness(ScenarioPackKind),
    PrepGridScale,
}

impl ScenarioPackSelection {
    fn load(self) -> Result<BenchmarkScenarioPack, CorpusError> {
        match self {
            Self::Harness(kind) => kind.load(),
            Self::PrepGridScale => load_prep_grid_scale_pack(),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let (pack_kind, scenario_id, output_path) = scenario_and_output_path_from_args();
    let pack = pack_kind.load()?;
    let scenario = pack
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == scenario_id)
        .ok_or_else(|| {
            format!(
                "unknown scenario '{scenario_id}' in pack '{}'; available ids: {}",
                pack_label(pack_kind),
                pack.scenarios
                    .iter()
                    .map(|scenario| scenario.scenario_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    let inspection = AStar.inspect(&scenario.grid, scenario.request);
    let bfs_result = Bfs.search(&scenario.grid, scenario.request);
    let walkable_cells = count_walkable_cells(&scenario.grid);
    let blocked_cells = scenario.grid.cell_count() - walkable_cells;

    let markdown = render_report(
        &pack.pack_id,
        pack.format_version,
        scenario,
        &inspection,
        &bfs_result,
        walkable_cells,
        blocked_cells,
    );
    write_output(&output_path, &markdown)?;
    println!("{}", output_path.display());

    Ok(())
}

fn scenario_and_output_path_from_args() -> (ScenarioPackSelection, String, PathBuf) {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => (
            ScenarioPackSelection::Harness(ScenarioPackKind::Uniform),
            DEFAULT_SCENARIO_ID.to_string(),
            default_output_path(
                ScenarioPackSelection::Harness(ScenarioPackKind::Uniform),
                DEFAULT_SCENARIO_ID,
            ),
        ),
        [single] => match parse_pack_kind(single) {
            Some(pack_kind) => (
                pack_kind,
                default_scenario_id(pack_kind).to_string(),
                default_output_path(pack_kind, default_scenario_id(pack_kind)),
            ),
            None => (
                ScenarioPackSelection::Harness(ScenarioPackKind::Uniform),
                single.clone(),
                default_output_path(
                    ScenarioPackSelection::Harness(ScenarioPackKind::Uniform),
                    single,
                ),
            ),
        },
        [first, second] => match parse_pack_kind(first) {
            Some(pack_kind) => (
                pack_kind,
                second.clone(),
                default_output_path(pack_kind, second),
            ),
            None => (
                ScenarioPackSelection::Harness(ScenarioPackKind::Uniform),
                first.clone(),
                PathBuf::from(second),
            ),
        },
        [first, second, third] => {
            let Some(pack_kind) = parse_pack_kind(first) else {
                eprintln!(
                    "usage: cargo run --example inspect_astar_rooms -- [uniform|atlas|community-derived] [scenario-id] [output-path]"
                );
                std::process::exit(2);
            };
            (pack_kind, second.clone(), PathBuf::from(third))
        }
        _ => {
            eprintln!(
                "usage: cargo run --example inspect_astar_rooms -- [uniform|atlas|community-derived] [scenario-id] [output-path]"
            );
            std::process::exit(2);
        }
    }
}

fn default_output_path(pack_kind: ScenarioPackSelection, scenario_id: &str) -> PathBuf {
    supporting_output_path(
        "inspections",
        format!(
            "astar-{}-{}-diagnostics.md",
            pack_slug(pack_kind),
            scenario_id.replace('/', "-")
        ),
    )
}

fn parse_pack_kind(value: &str) -> Option<ScenarioPackSelection> {
    match value {
        "uniform" | "scenario-pack-v0-alpha" => {
            Some(ScenarioPackSelection::Harness(ScenarioPackKind::Uniform))
        }
        "atlas" | "moving-ai-atlas-v0-alpha" => {
            Some(ScenarioPackSelection::Harness(ScenarioPackKind::Atlas))
        }
        "community-derived" | "community-benchmark-derived-scenario-pack-v0-alpha" => Some(
            ScenarioPackSelection::Harness(ScenarioPackKind::CommunityDerived),
        ),
        "story-grid-lab" | "story-grid-lab-pack-v0-alpha" => Some(ScenarioPackSelection::Harness(
            ScenarioPackKind::StoryGridLab,
        )),
        "story-weighted-lab" | "story-weighted-lab-pack-v0-alpha" => Some(
            ScenarioPackSelection::Harness(ScenarioPackKind::StoryWeightedLab),
        ),
        "prep-grid-scale" | "prep-grid-scale-pack-v0-alpha" => {
            Some(ScenarioPackSelection::PrepGridScale)
        }
        _ => None,
    }
}

fn default_scenario_id(pack_kind: ScenarioPackSelection) -> &'static str {
    match pack_kind {
        ScenarioPackSelection::Harness(ScenarioPackKind::Uniform) => DEFAULT_SCENARIO_ID,
        ScenarioPackSelection::Harness(ScenarioPackKind::Atlas) => "tiny-atlas-1",
        ScenarioPackSelection::Harness(ScenarioPackKind::CommunityDerived) => {
            "mai-rts-frontier-96x64"
        }
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryGridLab) => "open-field-96-q00",
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryWeightedLab) => {
            "weighted-bands-48-q00"
        }
        ScenarioPackSelection::PrepGridScale => "warehouse-128x96-q00",
        ScenarioPackSelection::Harness(ScenarioPackKind::Weighted) => {
            unreachable!("legacy weighted pack is not supported by this example")
        }
    }
}

fn pack_slug(pack_kind: ScenarioPackSelection) -> &'static str {
    match pack_kind {
        ScenarioPackSelection::Harness(ScenarioPackKind::Uniform) => "uniform",
        ScenarioPackSelection::Harness(ScenarioPackKind::Atlas) => "atlas",
        ScenarioPackSelection::Harness(ScenarioPackKind::CommunityDerived) => "community-derived",
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryGridLab) => "story-grid-lab",
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryWeightedLab) => "story-weighted-lab",
        ScenarioPackSelection::PrepGridScale => "prep-grid-scale",
        ScenarioPackSelection::Harness(ScenarioPackKind::Weighted) => {
            unreachable!("legacy weighted pack is not supported by this example")
        }
    }
}

fn pack_label(pack_kind: ScenarioPackSelection) -> &'static str {
    match pack_kind {
        ScenarioPackSelection::Harness(ScenarioPackKind::Uniform) => "uniform",
        ScenarioPackSelection::Harness(ScenarioPackKind::Atlas) => "atlas",
        ScenarioPackSelection::Harness(ScenarioPackKind::CommunityDerived) => "community-derived",
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryGridLab) => "story-grid-lab",
        ScenarioPackSelection::Harness(ScenarioPackKind::StoryWeightedLab) => "story-weighted-lab",
        ScenarioPackSelection::PrepGridScale => "prep-grid-scale",
        ScenarioPackSelection::Harness(ScenarioPackKind::Weighted) => {
            unreachable!("legacy weighted pack is not supported by this example")
        }
    }
}

fn count_walkable_cells(grid: &condor::Grid) -> usize {
    let mut walkable = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.is_walkable(Point::new(x, y)) {
                walkable += 1;
            }
        }
    }

    walkable
}

fn render_report(
    pack_id: &str,
    format_version: u32,
    scenario: &benchmark_scenario_pack::BenchmarkScenario,
    inspection: &condor::algorithms::astar::AStarInspection,
    bfs_result: &condor::SearchResult,
    walkable_cells: usize,
    blocked_cells: usize,
) -> String {
    let diagnostics = inspection.diagnostics;
    let result = inspection
        .result
        .as_ref()
        .expect("room inspection request should be valid");
    let bfs_result = bfs_result
        .as_ref()
        .expect("room BFS request should be valid");
    let visited_nodes = result.stats().visited_nodes;
    let stale_pop_rate = percent(diagnostics.stale_pops_skipped, diagnostics.frontier_pops);
    let accepted_relaxation_rate = percent(
        diagnostics.relaxations_accepted,
        diagnostics.relaxation_attempts,
    );
    let pushes_per_visited = ratio(diagnostics.frontier_pushes, visited_nodes);
    let frontier_peak_share = percent(diagnostics.peak_frontier_len, walkable_cells);
    let goal_cost_plateau_share = percent(diagnostics.goal_cost_plateau_pops, visited_nodes);
    let heuristic_slack_mean = ratio(diagnostics.heuristic_slack_sum, visited_nodes);
    let heuristic_slack_zero_share = percent(diagnostics.heuristic_slack_zero_pops, visited_nodes);
    let heuristic_slack_1_to_4_share =
        percent(diagnostics.heuristic_slack_1_to_4_pops, visited_nodes);
    let heuristic_slack_5_to_16_share =
        percent(diagnostics.heuristic_slack_5_to_16_pops, visited_nodes);
    let heuristic_slack_17_plus_share =
        percent(diagnostics.heuristic_slack_17_plus_pops, visited_nodes);

    format!(
        "# A* Diagnostics\n\n\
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
\n\
## Search outcome\n\n\
- Result found: `{result_found}`\n\
- Path cost: `{path_cost}`\n\
- A* visited nodes: `{astar_visited}`\n\
- BFS visited nodes: `{bfs_visited}`\n\
\n\
## Frontier diagnostics\n\n\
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
## Derived ratios\n\n\
- Stale-pop rate: `{stale_pop_rate:.2}%`\n\
- Accepted-relaxation rate: `{accepted_relaxation_rate:.2}%`\n\
- Frontier pushes per visited node: `{pushes_per_visited:.2}`\n\
- Peak frontier share of walkable cells: `{frontier_peak_share:.2}%`\n\
- Goal-cost plateau share of visited nodes: `{goal_cost_plateau_share:.2}%`\n\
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
- Max heuristic slack: `{max_heuristic_slack}`\n",
        scenario_id = scenario.scenario_id,
        pack_id = pack_id,
        format_version = format_version,
        benchmark_id = scenario.benchmark_id("astar"),
        family = scenario.family,
        slice = scenario.slice,
        width = scenario.width,
        height = scenario.height,
        movement_model = scenario.movement_model,
        cost_model = scenario.cost_model,
        benchmark_reason = scenario.benchmark_reason,
        walkable_cells = walkable_cells,
        blocked_cells = blocked_cells,
        result_found = result.is_found(),
        path_cost = result
            .cost()
            .map_or_else(|| "none".to_string(), |cost| cost.to_string()),
        astar_visited = visited_nodes,
        bfs_visited = bfs_result.stats().visited_nodes,
        frontier_pushes = diagnostics.frontier_pushes,
        frontier_pops = diagnostics.frontier_pops,
        stale_pops_skipped = diagnostics.stale_pops_skipped,
        peak_frontier_len = diagnostics.peak_frontier_len,
        relaxation_attempts = diagnostics.relaxation_attempts,
        relaxations_accepted = diagnostics.relaxations_accepted,
        distinct_estimated_total_costs_popped = diagnostics.distinct_estimated_total_costs_popped,
        max_equal_f_pop_run = diagnostics.max_equal_f_pop_run,
        goal_cost_plateau_pops = diagnostics.goal_cost_plateau_pops,
        stale_pop_rate = stale_pop_rate,
        accepted_relaxation_rate = accepted_relaxation_rate,
        pushes_per_visited = pushes_per_visited,
        frontier_peak_share = frontier_peak_share,
        goal_cost_plateau_share = goal_cost_plateau_share,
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
