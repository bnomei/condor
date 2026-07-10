//! Versioned TOML scenario packs for Criterion benchmark harnesses.
//!
//! Manifests are embedded at compile time from `fixtures/`. Each pack expands
//! into in-memory [`Grid`] + [`SearchRequest`] pairs with a stable
//! [`BenchmarkScenario::benchmark_id`].
//!
//! # Pack kinds
//!
//! | [`ScenarioPackKind`] | Fixture |
//! |----------------------|---------|
//! | `Uniform` | `benchmark_scenario_pack_v0.toml` |
//! | `Weighted` | `weighted_benchmark_scenario_pack_v0.toml` |
//! | `Atlas` | `atlas_scenario_pack_v0.toml` |
//! | `CommunityDerived` | `community_benchmark_derived_scenario_pack_v0.toml` |
//! | `StoryGridLab` | `story_grid_lab_pack_v0.toml` |
//! | `StoryWeightedLab` | `story_weighted_lab_pack_v0.toml` |
//! | `PrepGridScale` | `prep_grid_scale_pack_v0.toml` |
//!
//! # Filesystem boundary
//!
//! Synthetic generators build grids in memory. The `atlas` generator calls
//! [`crate::atlas::load_atlas_request`] and therefore reads `.map`/`.scen` from
//! disk. Reachability is verified with Bfs (uniform) or Dijkstra (weighted).

use std::error::Error;

use crate::{Bfs, Cell, Dijkstra, Grid, Pathfinder, Point, SearchRequest};
use serde::Deserialize;

const MANIFEST: &str = include_str!("../fixtures/benchmark_scenario_pack_v0.toml");
const WEIGHTED_MANIFEST: &str =
    include_str!("../fixtures/weighted_benchmark_scenario_pack_v0.toml");
const ATLAS_MANIFEST: &str = include_str!("../fixtures/atlas_scenario_pack_v0.toml");
const COMMUNITY_DERIVED_MANIFEST: &str =
    include_str!("../fixtures/community_benchmark_derived_scenario_pack_v0.toml");
const STORY_GRID_LAB_MANIFEST: &str = include_str!("../fixtures/story_grid_lab_pack_v0.toml");
const STORY_WEIGHTED_LAB_MANIFEST: &str =
    include_str!("../fixtures/story_weighted_lab_pack_v0.toml");
const PREP_GRID_SCALE_MANIFEST: &str = include_str!("../fixtures/prep_grid_scale_pack_v0.toml");

/// Selects which embedded scenario-pack manifest to load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioPackKind {
    Uniform,
    Weighted,
    Atlas,
    CommunityDerived,
    /// Multi-query Condor story lab pack (corpus S1).
    StoryGridLab,
    /// Multi-query weighted story lab pack (corpus S2).
    StoryWeightedLab,
    /// Prepared-grid multi-query scale pack (corpus S4; capture-only).
    PrepGridScale,
}

impl ScenarioPackKind {
    /// Loads the embedded manifest for this pack kind.
    pub fn load(self) -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
        match self {
            Self::Uniform => load_scenario_pack(),
            Self::Weighted => load_weighted_scenario_pack(),
            Self::Atlas => load_atlas_scenario_pack(),
            Self::CommunityDerived => load_community_benchmark_derived_scenario_pack(),
            Self::StoryGridLab => load_story_grid_lab_pack(),
            Self::StoryWeightedLab => load_story_weighted_lab_pack(),
            Self::PrepGridScale => load_prep_grid_scale_pack(),
        }
    }
}

/// Loaded scenario pack: id, format version, and materialized scenarios.
#[derive(Debug)]
pub struct BenchmarkScenarioPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<BenchmarkScenario>,
}

/// One benchmark-ready grid search scenario from a pack manifest.
#[derive(Debug)]
pub struct BenchmarkScenario {
    pub benchmark_path: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    /// Shared layout identity for multi-query story packs.
    pub map_id: Option<String>,
    /// Difficulty bucket label (`short` / `medium` / `long`), when present.
    pub difficulty_bucket: Option<String>,
    pub width: usize,
    pub height: usize,
    pub movement_model: String,
    pub cost_model: String,
    pub benchmark_reason: String,
    pub grid: Grid,
    pub request: SearchRequest,
    pub provenance: Option<AtlasProvenance>,
}

/// Source Moving AI files when a scenario was built from the `atlas` generator.
#[derive(Debug, Clone, PartialEq)]
pub struct AtlasProvenance {
    pub source_map: String,
    pub source_scen: String,
    pub source_line: usize,
    pub source_optimal_length: f64,
}

impl BenchmarkScenario {
    /// Returns the Criterion benchmark id: `{algorithm}/{benchmark_path}`.
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path)
    }
}

#[derive(Debug, Deserialize)]
struct ScenarioPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<ScenarioSpec>,
}

#[derive(Debug, Clone, Deserialize)]
struct ScenarioSpec {
    scenario_id: String,
    family: String,
    slice: String,
    generator: GeneratorKind,
    /// Optional shared layout id for multi-query story families.
    #[serde(default)]
    map_id: Option<String>,
    /// Optional difficulty bucket (`short` / `medium` / `long`).
    #[serde(default)]
    difficulty_bucket: Option<String>,
    width: usize,
    height: usize,
    start: [usize; 2],
    goal: [usize; 2],
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    seed: Option<u64>,
    block_modulus: Option<u32>,
    block_threshold: Option<u32>,
    partition_spacing: Option<usize>,
    gap_width: Option<usize>,
    aisle_spacing: Option<usize>,
    cross_aisle_spacing: Option<usize>,
    gap_x: Option<usize>,
    gap_y: Option<usize>,
    tooth_spacing: Option<usize>,
    #[serde(default)]
    cost_rectangles: Vec<CostRectangle>,
    source_map: Option<String>,
    source_scen: Option<String>,
    source_line: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
struct CostRectangle {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    cost: usize,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum GeneratorKind {
    OpenField,
    DensityScatter,
    RoomsAndCorridors,
    WarehouseAisles,
    GapWall,
    CombTeeth,
    Atlas,
}

/// Loads the uniform-cost synthetic scenario pack.
pub fn load_scenario_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(MANIFEST)
}

/// Loads the weighted-cost synthetic scenario pack.
pub fn load_weighted_scenario_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(WEIGHTED_MANIFEST)
}

/// Loads the Moving AI atlas-backed scenario pack (reads `.map`/`.scen` from disk).
pub fn load_atlas_scenario_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(ATLAS_MANIFEST)
}

/// Loads the multi-query Condor story grid lab pack (corpus S1).
pub fn load_story_grid_lab_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(STORY_GRID_LAB_MANIFEST)
}

/// Loads the multi-query weighted story lab pack (corpus S2).
pub fn load_story_weighted_lab_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(STORY_WEIGHTED_LAB_MANIFEST)
}

/// Loads the prepared-grid multi-query scale pack (corpus S4 warehouse scale).
///
/// Capture-only amortization probe; not wired into Criterion story-grid Covered rows.
pub fn load_prep_grid_scale_pack() -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(PREP_GRID_SCALE_MANIFEST)
}

/// Loads the community-atlas-derived local fixture scenario pack.
pub fn load_community_benchmark_derived_scenario_pack()
-> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    load_scenario_pack_from_str(COMMUNITY_DERIVED_MANIFEST)
}

fn load_scenario_pack_from_str(manifest: &str) -> Result<BenchmarkScenarioPack, Box<dyn Error>> {
    let pack: ScenarioPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected benchmark scenario-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    if pack.pack_id.trim().is_empty() {
        return Err("benchmark scenario-pack id must not be empty".into());
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(BenchmarkScenarioPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

fn build_scenario(spec: ScenarioSpec) -> Result<BenchmarkScenario, Box<dyn Error>> {
    if spec.movement_model != "4-way" {
        return Err(format!(
            "scenario '{}' uses unsupported movement model '{}'",
            spec.scenario_id, spec.movement_model
        )
        .into());
    }

    match spec.cost_model.as_str() {
        "uniform" | "weighted" => {}
        _ => {
            return Err(format!(
                "scenario '{}' uses unsupported cost model '{}'",
                spec.scenario_id, spec.cost_model
            )
            .into());
        }
    }

    if spec.benchmark_reason.trim().is_empty() {
        return Err(format!(
            "scenario '{}' is missing a benchmark reason",
            spec.scenario_id
        )
        .into());
    }

    let start = point(spec.start);
    let goal = point(spec.goal);
    let mut grid = Grid::new(spec.width, spec.height).map_err(|error| {
        format!(
            "scenario '{}' has invalid grid dimensions {}x{}: {error}",
            spec.scenario_id, spec.width, spec.height
        )
    })?;
    let mut provenance = None;

    match spec.generator {
        GeneratorKind::OpenField => {}
        GeneratorKind::DensityScatter => build_density_scatter(&mut grid, &spec, start, goal)?,
        GeneratorKind::RoomsAndCorridors => build_rooms_and_corridors(&mut grid, &spec)?,
        GeneratorKind::WarehouseAisles => build_warehouse_aisles(&mut grid, &spec)?,
        GeneratorKind::GapWall => build_gap_wall(&mut grid, &spec)?,
        GeneratorKind::CombTeeth => build_comb_teeth(&mut grid, &spec)?,
        GeneratorKind::Atlas => {
            let map_path = expect_param(spec.source_map.as_ref(), "source_map", &spec.scenario_id)?;
            let scen_path =
                expect_param(spec.source_scen.as_ref(), "source_scen", &spec.scenario_id)?;
            let line_index = expect_param(spec.source_line, "source_line", &spec.scenario_id)?;

            let (atlas_grid, atlas_request, source_optimal_length) =
                crate::atlas::load_atlas_request(map_path, scen_path, line_index)?;

            if atlas_grid.width() != spec.width || atlas_grid.height() != spec.height {
                return Err(format!(
                    "scenario '{}' map dimensions {}x{} do not match manifest {}x{}",
                    spec.scenario_id,
                    atlas_grid.width(),
                    atlas_grid.height(),
                    spec.width,
                    spec.height
                )
                .into());
            }

            if atlas_request.start != start || atlas_request.goal != goal {
                return Err(format!(
                    "scenario '{}' request {:?} does not match manifest starting at {:?}",
                    spec.scenario_id,
                    atlas_request,
                    [spec.start[0], spec.start[1]]
                )
                .into());
            }

            grid = atlas_grid;
            provenance = Some(AtlasProvenance {
                source_map: map_path.clone(),
                source_scen: scen_path.clone(),
                source_line: line_index,
                source_optimal_length,
            });
        }
    }

    apply_cost_rectangles(&mut grid, &spec)?;

    let request = SearchRequest::new(start, goal);
    let result = match spec.cost_model.as_str() {
        "uniform" => Bfs.search(&grid, request),
        "weighted" => Dijkstra.search(&grid, request),
        _ => unreachable!("cost model already validated"),
    };
    if !result.is_found() {
        return Err(format!(
            "scenario '{}' should be reachable for the benchmark pack",
            spec.scenario_id
        )
        .into());
    }

    Ok(BenchmarkScenario {
        benchmark_path: format!("{}/{}/{}", spec.slice, spec.family, spec.scenario_id),
        scenario_id: spec.scenario_id,
        family: spec.family,
        slice: spec.slice,
        map_id: spec.map_id,
        difficulty_bucket: spec.difficulty_bucket,
        width: spec.width,
        height: spec.height,
        movement_model: spec.movement_model,
        cost_model: spec.cost_model,
        benchmark_reason: spec.benchmark_reason,
        grid,
        request,
        provenance,
    })
}

fn build_density_scatter(
    grid: &mut Grid,
    spec: &ScenarioSpec,
    start: Point,
    goal: Point,
) -> Result<(), Box<dyn Error>> {
    let seed = expect_param(spec.seed, "seed", &spec.scenario_id)?;
    let modulus = u64::from(expect_nonzero_param(
        spec.block_modulus,
        "block_modulus",
        &spec.scenario_id,
    )?);
    let threshold = u64::from(expect_param(
        spec.block_threshold,
        "block_threshold",
        &spec.scenario_id,
    )?);

    for y in 0..spec.height {
        for x in 0..spec.width {
            let point = Point::new(x, y);
            if point == start || point == goal || y == 0 || x + 1 == spec.width {
                continue;
            }

            let noise = ((x as u64 * 73_856_093) ^ (y as u64 * 19_349_663) ^ seed) % modulus;
            if noise < threshold {
                set_blocked(grid, point)?;
            }
        }
    }

    Ok(())
}

fn build_rooms_and_corridors(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), Box<dyn Error>> {
    let spacing = expect_nonzero_param(
        spec.partition_spacing,
        "partition_spacing",
        &spec.scenario_id,
    )?;
    let gap_width = expect_param(spec.gap_width, "gap_width", &spec.scenario_id)?;

    for wall_x in (spacing..spec.width.saturating_sub(1)).step_by(spacing) {
        let wall_index = wall_x / spacing;
        let gap_start = if wall_index.is_multiple_of(2) {
            spacing / 2
        } else {
            spec.height.saturating_sub((spacing / 2) + gap_width)
        };

        for y in 0..spec.height {
            if (gap_start..gap_start + gap_width).contains(&y) {
                continue;
            }
            set_blocked(grid, Point::new(wall_x, y))?;
        }
    }

    Ok(())
}

fn build_warehouse_aisles(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), Box<dyn Error>> {
    let aisle_spacing =
        expect_nonzero_param(spec.aisle_spacing, "aisle_spacing", &spec.scenario_id)?;
    let cross_aisle_spacing = expect_nonzero_param(
        spec.cross_aisle_spacing,
        "cross_aisle_spacing",
        &spec.scenario_id,
    )?;

    for shelf_x in (aisle_spacing..spec.width.saturating_sub(1)).step_by(aisle_spacing) {
        for y in 0..spec.height {
            if y % cross_aisle_spacing == 0 || y + 1 == spec.height {
                continue;
            }
            set_blocked(grid, Point::new(shelf_x, y))?;
        }
    }

    Ok(())
}

fn build_gap_wall(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), Box<dyn Error>> {
    let gap_x = expect_param(spec.gap_x, "gap_x", &spec.scenario_id)?;
    let gap_y = expect_param(spec.gap_y, "gap_y", &spec.scenario_id)?;

    for y in 0..spec.height {
        if y != gap_y {
            set_blocked(grid, Point::new(gap_x, y))?;
        }
    }

    Ok(())
}

fn build_comb_teeth(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), Box<dyn Error>> {
    let tooth_spacing =
        expect_nonzero_param(spec.tooth_spacing, "tooth_spacing", &spec.scenario_id)?;

    for tooth_x in (2..spec.width.saturating_sub(1)).step_by(tooth_spacing) {
        for y in 1..spec.height {
            if y + 1 == spec.height {
                continue;
            }
            set_blocked(grid, Point::new(tooth_x, y))?;
        }
    }

    Ok(())
}

fn point(raw: [usize; 2]) -> Point {
    Point::new(raw[0], raw[1])
}

fn apply_cost_rectangles(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), Box<dyn Error>> {
    if spec.cost_model == "uniform" && !spec.cost_rectangles.is_empty() {
        return Err(format!(
            "scenario '{}' declares cost rectangles but uses uniform cost",
            spec.scenario_id
        )
        .into());
    }

    for rectangle in &spec.cost_rectangles {
        for y in rectangle.y..rectangle.y + rectangle.height {
            for x in rectangle.x..rectangle.x + rectangle.width {
                let point = Point::new(x, y);
                if !grid.contains(point) {
                    return Err(format!(
                        "cost rectangle for scenario '{}' extends outside the grid at ({x}, {y})",
                        spec.scenario_id
                    )
                    .into());
                }

                match grid.set_traversal_cost(point, rectangle.cost) {
                    Ok(true) => {}
                    Ok(false) => {
                        return Err(format!(
                            "scenario '{}' assigns traversal cost to a blocked or invalid cell at ({x}, {y})",
                            spec.scenario_id
                        )
                        .into());
                    }
                    Err(error) => {
                        return Err(format!(
                            "scenario '{}' assigns invalid traversal cost at ({x}, {y}): {error}",
                            spec.scenario_id
                        )
                        .into());
                    }
                }
            }
        }
    }

    Ok(())
}

fn set_blocked(grid: &mut Grid, point: Point) -> Result<(), Box<dyn Error>> {
    if !grid.set_cell(point, Cell::Blocked) {
        return Err(format!("point ({}, {}) is outside the grid", point.x, point.y).into());
    }
    Ok(())
}

fn expect_param<T: Copy>(
    value: Option<T>,
    name: &str,
    scenario_id: &str,
) -> Result<T, Box<dyn Error>> {
    value.ok_or_else(|| format!("scenario '{scenario_id}' is missing '{name}'").into())
}

fn expect_nonzero_param<T>(
    value: Option<T>,
    name: &str,
    scenario_id: &str,
) -> Result<T, Box<dyn Error>>
where
    T: Copy + PartialEq + From<u8>,
{
    let value = expect_param(value, name, scenario_id)?;
    if value == T::from(0u8) {
        return Err(format!(
            "scenario '{scenario_id}' parameter '{name}' must be greater than zero"
        )
        .into());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::load_scenario_pack_from_str;

    #[test]
    fn zero_grid_dimensions_return_error_instead_of_panicking() {
        let manifest = r#"
pack_id = "zero-dimension-pack"
format_version = 1

[[scenarios]]
scenario_id = "zero-width"
family = "synthetic"
slice = "test"
generator = "open-field"
width = 0
height = 5
start = [0, 0]
goal = [0, 4]
movement_model = "4-way"
cost_model = "uniform"
benchmark_reason = "zero-width dimension guard"
"#;

        let error = load_scenario_pack_from_str(manifest)
            .expect_err("zero width should return a structured error");
        assert!(
            error.to_string().contains("invalid grid dimensions"),
            "unexpected error: {error}"
        );
    }

    fn manifest_with(generator: &str, extra: &str) -> String {
        format!(
            "pack_id = \"x\"\n\
             format_version = 1\n\n\
             [[scenarios]]\n\
             scenario_id = \"s\"\n\
             family = \"f\"\n\
             slice = \"sl\"\n\
             generator = \"{generator}\"\n\
             width = 8\n\
             height = 8\n\
             start = [0, 0]\n\
             goal = [7, 7]\n\
             movement_model = \"4-way\"\n\
             cost_model = \"uniform\"\n\
             benchmark_reason = \"r\"\n\
             {extra}\n"
        )
    }

    #[test]
    fn zero_valued_generator_parameters_return_error_instead_of_panicking() {
        let cases = [
            (
                "density-scatter",
                "seed = 1\nblock_modulus = 0\nblock_threshold = 1",
            ),
            (
                "rooms-and-corridors",
                "partition_spacing = 0\ngap_width = 2",
            ),
            (
                "warehouse-aisles",
                "aisle_spacing = 0\ncross_aisle_spacing = 2",
            ),
            (
                "warehouse-aisles",
                "aisle_spacing = 2\ncross_aisle_spacing = 0",
            ),
            ("comb-teeth", "tooth_spacing = 0"),
        ];

        for (generator, extra) in cases {
            let manifest = manifest_with(generator, extra);
            let error = load_scenario_pack_from_str(&manifest).unwrap_err();
            assert!(
                error.to_string().contains("must be greater than zero"),
                "unexpected error for {generator} ({extra:?}): {error}"
            );
        }
    }
}
