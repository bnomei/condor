//! Versioned TOML **scenario packs** for Criterion benchmark harnesses.
//!
//! Manifests are embedded at compile time from `fixtures/`. Each pack expands
//! into in-memory [`Grid`] + [`SearchRequest`] pairs with a stable
//! [`BenchmarkScenario::benchmark_id`]. Story packs and community-derived packs
//! share this materialization path with the uniform/weighted smoke corpora.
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

use crate::{
    ArtifactDataError, ArtifactLoadError, Bfs, Cell, Dijkstra, Grid, Pathfinder, Point,
    SearchRequest,
};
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
    /// Uniform-cost synthetic smoke pack.
    Uniform,
    /// Weighted-cost synthetic pack.
    Weighted,
    /// Moving AI atlas-backed pack (reads `.map`/`.scen` on load).
    Atlas,
    /// Condor-owned community-derived local fixtures.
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
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] when the selected manifest is malformed or
    /// a scenario cannot be materialized.
    pub fn load(self) -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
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
    /// Stable pack identifier from the manifest.
    pub pack_id: String,
    /// Embedded pack format version (currently `1`).
    pub format_version: u32,
    /// Materialized scenarios in manifest order.
    pub scenarios: Vec<BenchmarkScenario>,
}

/// One benchmark-ready grid search scenario from a pack manifest.
#[derive(Debug)]
pub struct BenchmarkScenario {
    /// Path segment used inside Criterion ids (`{algorithm}/{benchmark_path}`).
    pub benchmark_path: String,
    /// Stable scenario identifier within the pack.
    pub scenario_id: String,
    /// Family label for grouping and story gates.
    pub family: String,
    /// Slice within the family.
    pub slice: String,
    /// Shared layout identity for multi-query story packs.
    pub map_id: Option<String>,
    /// Difficulty bucket label (`short` / `medium` / `long`), when present.
    pub difficulty_bucket: Option<String>,
    /// Grid width.
    pub width: usize,
    /// Grid height.
    pub height: usize,
    /// Movement model string (pack requires `4-way` for synthetic/atlas loaders).
    pub movement_model: String,
    /// Cost model label from the manifest.
    pub cost_model: String,
    /// Human-readable reason this scenario is in the pack.
    pub benchmark_reason: String,
    /// Materialized walkable grid.
    pub grid: Grid,
    /// Start/goal request for the scenario.
    pub request: SearchRequest,
    /// Moving AI provenance when the `atlas` generator was used.
    pub provenance: Option<AtlasProvenance>,
}

/// Source Moving AI files when a scenario was built from the `atlas` generator.
#[derive(Debug, Clone, PartialEq)]
pub struct AtlasProvenance {
    /// Path to the source `.map` file.
    pub source_map: String,
    /// Path to the source `.scen` file.
    pub source_scen: String,
    /// 0-based data line index within the scenario file.
    pub source_line: usize,
    /// Optimal length field from the scenario line (provenance only).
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
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_scenario_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("uniform benchmark scenario pack", MANIFEST)
}

/// Loads the weighted-cost synthetic scenario pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_weighted_scenario_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("weighted benchmark scenario pack", WEIGHTED_MANIFEST)
}

/// Loads the Moving AI atlas-backed scenario pack (reads `.map`/`.scen` from disk).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed, a
/// scenario cannot be materialized, or an atlas map/scenario file fails to load.
pub fn load_atlas_scenario_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("atlas benchmark scenario pack", ATLAS_MANIFEST)
}

/// Loads the multi-query Condor story grid lab pack (corpus S1).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_story_grid_lab_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("story grid-lab pack", STORY_GRID_LAB_MANIFEST)
}

/// Loads the multi-query weighted story lab pack (corpus S2).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_story_weighted_lab_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("story weighted-lab pack", STORY_WEIGHTED_LAB_MANIFEST)
}

/// Loads the prepared-grid multi-query scale pack (corpus S4 warehouse scale).
///
/// Capture-only amortization probe; not wired into Criterion story-grid Covered rows.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_prep_grid_scale_pack() -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack("prepared-grid scale pack", PREP_GRID_SCALE_MANIFEST)
}

/// Loads the community-atlas-derived local fixture scenario pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_community_benchmark_derived_scenario_pack()
-> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_named_scenario_pack(
        "community-derived benchmark scenario pack",
        COMMUNITY_DERIVED_MANIFEST,
    )
}

fn load_named_scenario_pack(
    _artifact: &'static str,
    manifest: &str,
) -> Result<BenchmarkScenarioPack, ArtifactLoadError> {
    load_scenario_pack_from_str(manifest).map_err(ArtifactLoadError::benchmark)
}

fn load_scenario_pack_from_str(manifest: &str) -> Result<BenchmarkScenarioPack, ArtifactDataError> {
    let pack: ScenarioPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "benchmark scenario pack",
            pack.format_version,
        ));
    }

    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::empty_identifier(
            "benchmark scenario pack",
            "pack_id",
        ));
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

fn build_scenario(spec: ScenarioSpec) -> Result<BenchmarkScenario, ArtifactDataError> {
    if spec.movement_model != "4-way" {
        return Err(ArtifactDataError::invalid_value(
            spec.scenario_id.clone(),
            "movement_model",
            crate::ArtifactContractLocation::NONE,
            &spec.movement_model,
        ));
    }

    match spec.cost_model.as_str() {
        "uniform" | "weighted" => {}
        _ => {
            return Err(ArtifactDataError::invalid_value(
                spec.scenario_id.clone(),
                "cost_model",
                crate::ArtifactContractLocation::NONE,
                &spec.cost_model,
            ));
        }
    }

    if spec.benchmark_reason.trim().is_empty() {
        return Err(ArtifactDataError::missing_required_field(
            spec.scenario_id.clone(),
            "benchmark_reason",
        ));
    }

    let start = point(spec.start);
    let goal = point(spec.goal);
    let mut grid = Grid::new(spec.width, spec.height)?;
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
                crate::atlas::load_atlas_request(map_path, scen_path, line_index)
                    .map_err(ArtifactLoadError::into_data)?;

            if atlas_grid.width() != spec.width || atlas_grid.height() != spec.height {
                return Err(ArtifactDataError::inconsistent_data(
                    spec.scenario_id.clone(),
                    "source_map/dimensions",
                    crate::ArtifactContractLocation::NONE,
                    format!("{}x{}", atlas_grid.width(), atlas_grid.height()),
                ));
            }

            if atlas_request.start != start || atlas_request.goal != goal {
                return Err(ArtifactDataError::inconsistent_data(
                    spec.scenario_id.clone(),
                    "source_scen/start_goal",
                    crate::ArtifactContractLocation::NONE,
                    format!("{:?}", atlas_request),
                ));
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
    }?;
    if !result.is_found() {
        return Err(ArtifactDataError::inconsistent_data(
            spec.scenario_id.clone(),
            "start/goal",
            crate::ArtifactContractLocation::NONE,
            "unreachable",
        ));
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
) -> Result<(), ArtifactDataError> {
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

fn build_rooms_and_corridors(
    grid: &mut Grid,
    spec: &ScenarioSpec,
) -> Result<(), ArtifactDataError> {
    let spacing = expect_nonzero_param(
        spec.partition_spacing,
        "partition_spacing",
        &spec.scenario_id,
    )?;
    let gap_width = expect_param(spec.gap_width, "gap_width", &spec.scenario_id)?;
    crate::grid_generators::apply_rooms_and_corridors(grid, spacing, gap_width)
}

fn build_warehouse_aisles(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), ArtifactDataError> {
    let aisle_spacing =
        expect_nonzero_param(spec.aisle_spacing, "aisle_spacing", &spec.scenario_id)?;
    let cross_aisle_spacing = expect_nonzero_param(
        spec.cross_aisle_spacing,
        "cross_aisle_spacing",
        &spec.scenario_id,
    )?;
    crate::grid_generators::apply_warehouse_aisles(grid, aisle_spacing, cross_aisle_spacing)
}

fn build_gap_wall(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), ArtifactDataError> {
    let gap_x = expect_param(spec.gap_x, "gap_x", &spec.scenario_id)?;
    let gap_y = expect_param(spec.gap_y, "gap_y", &spec.scenario_id)?;

    for y in 0..spec.height {
        if y != gap_y {
            set_blocked(grid, Point::new(gap_x, y))?;
        }
    }

    Ok(())
}

fn build_comb_teeth(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), ArtifactDataError> {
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

fn apply_cost_rectangles(grid: &mut Grid, spec: &ScenarioSpec) -> Result<(), ArtifactDataError> {
    if spec.cost_model == "uniform" && !spec.cost_rectangles.is_empty() {
        return Err(ArtifactDataError::inconsistent_data(
            spec.scenario_id.clone(),
            "cost_model/cost_rectangles",
            crate::ArtifactContractLocation::NONE,
            &spec.cost_model,
        ));
    }

    for rectangle in &spec.cost_rectangles {
        for y in rectangle.y..rectangle.y + rectangle.height {
            for x in rectangle.x..rectangle.x + rectangle.width {
                let point = Point::new(x, y);
                if !grid.contains(point) {
                    return Err(ArtifactDataError::out_of_bounds(
                        spec.scenario_id.clone(),
                        "cost_rectangles",
                        crate::ArtifactContractLocation::row_column(y, x),
                        format!("{x},{y}"),
                    ));
                }

                grid.set_traversal_cost(point, rectangle.cost)?;
            }
        }
    }

    Ok(())
}

fn set_blocked(grid: &mut Grid, point: Point) -> Result<(), ArtifactDataError> {
    grid.set_cell(point, Cell::Blocked)?;
    Ok(())
}

fn expect_param<T: Copy>(
    value: Option<T>,
    name: &str,
    scenario_id: &str,
) -> Result<T, ArtifactDataError> {
    value.ok_or_else(|| ArtifactDataError::missing_required_field(scenario_id, name))
}

fn expect_nonzero_param<T>(
    value: Option<T>,
    name: &str,
    scenario_id: &str,
) -> Result<T, ArtifactDataError>
where
    T: Copy + PartialEq + From<u8>,
{
    let value = expect_param(value, name, scenario_id)?;
    if value == T::from(0u8) {
        return Err(ArtifactDataError::invalid_value(
            scenario_id,
            name,
            crate::ArtifactContractLocation::NONE,
            0,
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::load_scenario_pack_from_str;
    use crate::{
        ArtifactContractError, ArtifactContractLocation, ArtifactDataError, GridBuildError,
    };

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
        assert!(matches!(
            error,
            ArtifactDataError::GridBuild(GridBuildError::ZeroWidth)
        ));
    }

    #[test]
    fn overflowing_grid_dimensions_preserve_grid_build_source() {
        let manifest = format!(
            r#"
pack_id = "overflow-dimension-pack"
format_version = 1

[[scenarios]]
scenario_id = "overflowing-grid"
family = "synthetic"
slice = "test"
generator = "open-field"
width = {}
height = 3
start = [0, 0]
goal = [0, 2]
movement_model = "4-way"
cost_model = "uniform"
benchmark_reason = "cell-count overflow guard"
"#,
            i64::MAX
        );

        let error = load_scenario_pack_from_str(&manifest)
            .expect_err("overflowing dimensions should preserve GridBuildError");
        assert!(matches!(
            error,
            ArtifactDataError::GridBuild(GridBuildError::CellCountOverflow {
                width,
                height: 3,
            })
                if width == i64::MAX as usize
        ));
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
                "block_modulus",
            ),
            (
                "rooms-and-corridors",
                "partition_spacing = 0\ngap_width = 2",
                "partition_spacing",
            ),
            (
                "warehouse-aisles",
                "aisle_spacing = 0\ncross_aisle_spacing = 2",
                "aisle_spacing",
            ),
            (
                "warehouse-aisles",
                "aisle_spacing = 2\ncross_aisle_spacing = 0",
                "cross_aisle_spacing",
            ),
            ("comb-teeth", "tooth_spacing = 0", "tooth_spacing"),
        ];

        for (generator, extra, field) in cases {
            let manifest = manifest_with(generator, extra);
            let error = load_scenario_pack_from_str(&manifest).unwrap_err();
            assert!(
                matches!(
                    error,
                    ArtifactDataError::Contract(contract)
                        if *contract == ArtifactContractError::InvalidValue {
                            artifact: "s".into(),
                            field: field.into(),
                            location: ArtifactContractLocation::NONE,
                            value: "0".into(),
                        }
                ),
                "unexpected error for {generator} ({extra:?})"
            );
        }
    }
}
