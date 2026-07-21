//! Catalog of Condor-owned **derived benchmark families** informed by community suites.
//!
//! Records local families (and normalized scenario rows) inspired or derived from
//! external suites such as Moving AI and Iron Harvest **without redistributing**
//! upstream assets. Docs, exports, and the condor-lab TUI browse this atlas
//! instead of pulling raw third-party corpora into the repository.
//!
//! Materialized scenarios load from the embedded community-derived scenario pack
//! ([`COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH`]) via
//! [`CommunityBenchmarkAtlas::load_pack`].
//!
//! # Examples
//!
//! ```
//! use condor_bench::community_benchmark_atlas::{
//!     CommunityBenchmarkAtlas, CommunityBenchmarkDerivationMode,
//! };
//!
//! let families = CommunityBenchmarkAtlas::families();
//! assert!(families.iter().any(|family| {
//!     family.derivation_mode() == CommunityBenchmarkDerivationMode::Derived
//! }));
//! ```

use condor_harness::benchmark_scenario_pack::{
    BenchmarkScenarioPack, load_community_benchmark_derived_scenario_pack,
};
use std::io;

/// Canonical manifest path for the first derived community benchmark pack.
pub const COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH: &str =
    "fixtures/community_benchmark_derived_scenario_pack_v0.toml";

/// How directly a Condor family is tied to the cited community source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunityBenchmarkDerivationMode {
    /// Condor translated benchmark properties into a new local family.
    Derived,
    /// Condor kept the source as an inspiration note rather than a close translation.
    Inspired,
}

impl CommunityBenchmarkDerivationMode {
    /// Returns the stable export label for the derivation mode.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Derived => "derived",
            Self::Inspired => "inspired",
        }
    }
}

/// One local derived benchmark family tracked in the community atlas.
///
/// Provenance is Condor-owned; upstream assets are cited but not redistributed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunityBenchmarkFamily {
    family_id: &'static str,
    display_name: &'static str,
    source_name: &'static str,
    source_url: &'static str,
    citation: &'static str,
    derivation_mode: CommunityBenchmarkDerivationMode,
    supported_problem_models: &'static [&'static str],
    manifest_path: &'static str,
    local_fixture_status: &'static str,
    inspiration_note: &'static str,
    rationale: &'static str,
}

impl CommunityBenchmarkFamily {
    /// Returns the stable family identifier.
    #[must_use]
    pub const fn family_id(self) -> &'static str {
        self.family_id
    }

    /// Returns the human-readable local family label.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        self.display_name
    }

    /// Returns the cited upstream benchmark suite.
    #[must_use]
    pub const fn source_name(self) -> &'static str {
        self.source_name
    }

    /// Returns the source benchmark URL.
    #[must_use]
    pub const fn source_url(self) -> &'static str {
        self.source_url
    }

    /// Returns the short citation for the source suite.
    #[must_use]
    pub const fn citation(self) -> &'static str {
        self.citation
    }

    /// Returns how directly Condor translated the source.
    #[must_use]
    pub const fn derivation_mode(self) -> CommunityBenchmarkDerivationMode {
        self.derivation_mode
    }

    /// Returns the current Condor problem models served by this local family.
    #[must_use]
    pub const fn supported_problem_models(self) -> &'static [&'static str] {
        self.supported_problem_models
    }

    /// Returns the local manifest path for this derived family.
    #[must_use]
    pub const fn manifest_path(self) -> &'static str {
        self.manifest_path
    }

    /// Returns the current local fixture status for the family.
    #[must_use]
    pub const fn local_fixture_status(self) -> &'static str {
        self.local_fixture_status
    }

    /// Returns the short provenance note for the family.
    #[must_use]
    pub const fn inspiration_note(self) -> &'static str {
        self.inspiration_note
    }

    /// Returns the reason Condor keeps this family on record.
    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

/// One normalized scenario row in the derived community benchmark atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityBenchmarkScenarioRow {
    family_id: &'static str,
    scenario_id: String,
    benchmark_path: String,
    manifest_path: &'static str,
    local_availability: bool,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    start: [usize; 2],
    goal: [usize; 2],
    source_name: &'static str,
    source_url: &'static str,
    citation: &'static str,
    derivation_mode: CommunityBenchmarkDerivationMode,
    inspiration_note: &'static str,
}

impl CommunityBenchmarkScenarioRow {
    /// Returns the family identifier for this scenario.
    #[must_use]
    pub const fn family_id(&self) -> &'static str {
        self.family_id
    }

    /// Returns the local scenario identifier.
    #[must_use]
    pub fn scenario_id(&self) -> &str {
        &self.scenario_id
    }

    /// Returns the canonical benchmark path.
    #[must_use]
    pub fn benchmark_path(&self) -> &str {
        &self.benchmark_path
    }

    /// Returns the manifest path that stages this scenario.
    #[must_use]
    pub const fn manifest_path(&self) -> &'static str {
        self.manifest_path
    }

    /// Returns whether the scenario is staged locally.
    #[must_use]
    pub const fn local_availability(&self) -> bool {
        self.local_availability
    }

    /// Returns the grid width.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Returns the grid height.
    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    /// Returns the current movement model.
    #[must_use]
    pub fn movement_model(&self) -> &str {
        &self.movement_model
    }

    /// Returns the current cost model.
    #[must_use]
    pub fn cost_model(&self) -> &str {
        &self.cost_model
    }

    /// Returns the benchmark rationale for the scenario.
    #[must_use]
    pub fn benchmark_reason(&self) -> &str {
        &self.benchmark_reason
    }

    /// Returns the staged start coordinate.
    #[must_use]
    pub const fn start(&self) -> [usize; 2] {
        self.start
    }

    /// Returns the staged goal coordinate.
    #[must_use]
    pub const fn goal(&self) -> [usize; 2] {
        self.goal
    }

    /// Returns the cited upstream source name.
    #[must_use]
    pub const fn source_name(&self) -> &'static str {
        self.source_name
    }

    /// Returns the source benchmark URL.
    #[must_use]
    pub const fn source_url(&self) -> &'static str {
        self.source_url
    }

    /// Returns the short citation for the source suite.
    #[must_use]
    pub const fn citation(&self) -> &'static str {
        self.citation
    }

    /// Returns how directly the local family was derived from the source.
    #[must_use]
    pub const fn derivation_mode(&self) -> CommunityBenchmarkDerivationMode {
        self.derivation_mode
    }

    /// Returns the local provenance note.
    #[must_use]
    pub const fn inspiration_note(&self) -> &'static str {
        self.inspiration_note
    }
}

const COMMUNITY_BENCHMARK_FAMILIES: [CommunityBenchmarkFamily; 2] = [
    CommunityBenchmarkFamily {
        family_id: "mai-rts-frontier",
        display_name: "Moving AI RTS Frontier",
        source_name: "Moving AI Benchmarks",
        source_url: "https://www.movingai.com/benchmarks/",
        citation: "Nathan Sturtevant, Benchmarks for Grid-Based Pathfinding (2012)",
        derivation_mode: CommunityBenchmarkDerivationMode::Derived,
        supported_problem_models: &["grid"],
        manifest_path: COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH,
        local_fixture_status: "staged-local-fixtures",
        inspiration_note: "Derived from Moving AI's RTS-style low-linearity frontier layouts and bucketed scenario-selection discipline; not an official Moving AI map.",
        rationale: "Broader frontier and flank-route pressure for Condor's current grid harness.",
    },
    CommunityBenchmarkFamily {
        family_id: "ih-raster-choke",
        display_name: "Iron Harvest Raster Choke",
        source_name: "Iron Harvest Benchmarks",
        source_url: "https://benchmarks.pathfinding.ai/2d-benchmarks/grid-maps/",
        citation: "Harabor, Hechenberger, Jahn, Benchmarks for Pathfinding Search: Iron Harvest (2022)",
        derivation_mode: CommunityBenchmarkDerivationMode::Inspired,
        supported_problem_models: &["grid"],
        manifest_path: COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH,
        local_fixture_status: "staged-local-fixtures",
        inspiration_note: "Inspired by Iron Harvest rasterization-sensitive choke pressure and cross-surface intent; uses only Condor-owned local fixtures.",
        rationale: "Choke and detour pressure that later polygonal and navmesh lanes can mirror without redistributing upstream assets.",
    },
];

/// Static atlas over the first local derived community benchmark families.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommunityBenchmarkAtlas;

impl CommunityBenchmarkAtlas {
    /// Returns the canonical derived family catalog.
    #[must_use]
    pub const fn families() -> &'static [CommunityBenchmarkFamily] {
        &COMMUNITY_BENCHMARK_FAMILIES
    }

    /// Loads the embedded community-derived scenario pack from
    /// [`COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH`].
    ///
    /// Does not download upstream corpora; only Condor-owned fixtures are read.
    ///
    /// # Errors
    ///
    /// Returns [`condor::ArtifactLoadError`] when the embedded pack is malformed
    /// or a scenario cannot be materialized.
    pub fn load_pack() -> Result<BenchmarkScenarioPack, condor::ArtifactLoadError> {
        load_community_benchmark_derived_scenario_pack()
    }

    /// Returns normalized scenario rows for all locally staged starter scenarios.
    ///
    /// Joins [`Self::load_pack`] with [`Self::families`].
    ///
    /// # Errors
    ///
    /// Returns an error when the pack fails to load or a scenario's `family`
    /// field does not match a known atlas family id.
    pub fn scenario_index() -> Result<Vec<CommunityBenchmarkScenarioRow>, Box<dyn std::error::Error>>
    {
        let pack = Self::load_pack()?;
        pack.scenarios
            .iter()
            .map(|scenario| {
                let family = find_family(scenario.family.as_str()).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "community benchmark atlas has unknown scenario family '{}'",
                            scenario.family
                        ),
                    )
                })?;

                Ok(CommunityBenchmarkScenarioRow {
                    family_id: family.family_id(),
                    scenario_id: scenario.scenario_id.clone(),
                    benchmark_path: scenario.benchmark_path.clone(),
                    manifest_path: family.manifest_path(),
                    local_availability: true,
                    width: scenario.width,
                    height: scenario.height,
                    movement_model: scenario.movement_model.clone(),
                    cost_model: scenario.cost_model.clone(),
                    benchmark_reason: scenario.benchmark_reason.clone(),
                    start: [scenario.request.start.x, scenario.request.start.y],
                    goal: [scenario.request.goal.x, scenario.request.goal.y],
                    source_name: family.source_name(),
                    source_url: family.source_url(),
                    citation: family.citation(),
                    derivation_mode: family.derivation_mode(),
                    inspiration_note: family.inspiration_note(),
                })
            })
            .collect()
    }
}

fn find_family(family_id: &str) -> Option<CommunityBenchmarkFamily> {
    COMMUNITY_BENCHMARK_FAMILIES
        .iter()
        .copied()
        .find(|family| family.family_id() == family_id)
}

#[cfg(test)]
mod tests {
    use super::{CommunityBenchmarkAtlas, CommunityBenchmarkDerivationMode};

    #[test]
    fn community_benchmark_atlas_lists_expected_families() {
        let families = CommunityBenchmarkAtlas::families();
        assert_eq!(families.len(), 2);
        assert!(families.iter().any(|family| {
            family.family_id() == "mai-rts-frontier"
                && family.derivation_mode() == CommunityBenchmarkDerivationMode::Derived
                && family.local_fixture_status() == "staged-local-fixtures"
        }));
        assert!(families.iter().any(|family| {
            family.family_id() == "ih-raster-choke"
                && family.derivation_mode() == CommunityBenchmarkDerivationMode::Inspired
                && family.local_fixture_status() == "staged-local-fixtures"
        }));
    }

    #[test]
    fn community_benchmark_atlas_indexes_local_rows() {
        let rows = CommunityBenchmarkAtlas::scenario_index().expect("scenario index should load");
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|row| row.local_availability()));
        assert!(
            rows.iter()
                .any(|row| row.family_id() == "mai-rts-frontier"
                    && !row.inspiration_note().is_empty())
        );
        assert!(
            rows.iter()
                .any(|row| row.family_id() == "ih-raster-choke"
                    && !row.inspiration_note().is_empty())
        );
    }
}
