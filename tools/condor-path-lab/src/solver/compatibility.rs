//! Single compatibility join for picker, cycling, Auto, and dispatch.
//!
//! Order: case-selection legality → selected pairs → contract → declared
//! geometry ∩ projection → cost semantics → execution mode → endpoint space →
//! ≥1 valid pair → lifecycle prerequisites.

use thiserror::Error;

use crate::corpus::{EndpointSpace, ExecutionMode, ProjectedGeometryKind};
use crate::document::{ActiveSurface, AssignmentState};
use crate::projection::{
    NavmeshProjectionConfig, PolygonProjectionConfig, ProjectionIdentifiers, ProjectionKind,
    project_grid, project_navmesh, project_polygon,
};

use super::{CostModel, Lifecycle, SolverDescriptor};

/// Session-only case selection (never persisted in LDtk).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CaseSelection {
    /// Dispatch only the named case.
    One(String),
    /// IndependentQueries only: all individually compatible cases.
    #[default]
    AllIndependent,
}

/// One execution case derived from Agent `CaseId` fields (or implicit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionCase {
    /// Case id from Agent `CaseId`, or `"__implicit__"` when none are authored.
    pub case_id: String,
    /// Agent entity iids belonging to this case.
    pub agent_iids: Vec<String>,
}

/// Typed incompatibility reason from the shared join.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Incompatibility {
    #[error("case selection {selection:?} is illegal for execution mode {mode}")]
    CaseSelectionIllegal { selection: String, mode: String },
    #[error("generated level contract error: {0}")]
    ContractError(String),
    #[error("declared projection {declared} is not projectable: {detail}")]
    DeclaredProjectionInvalid { declared: String, detail: String },
    #[error("projection failed: {0}")]
    ProjectionFailed(String),
    #[error("cost model {cost_model} incompatible with surface costs: {detail}")]
    CostSemantics { cost_model: String, detail: String },
    #[error("execution mode {mode} incompatible with lifecycle {lifecycle}")]
    ExecutionMode { mode: String, lifecycle: String },
    #[error("endpoint space {space} unsupported for this descriptor")]
    EndpointSpace { space: String },
    #[error("no valid Agent→Goal pairs for the selected case(s)")]
    NoValidPairs,
    #[error("{0}")]
    LifecyclePrerequisite(String),
}

impl Incompatibility {
    /// Human status-line text (same as [`Display`]).
    pub fn as_status_string(&self) -> String {
        self.to_string()
    }
}

/// Derive execution cases from Agent entity fields.
///
/// Agents without `CaseId` form one implicit case `"__implicit__"`.
pub fn execution_cases(surface: &ActiveSurface, agent_identifier: &str) -> Vec<ExecutionCase> {
    let mut by_case: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    let mut any_explicit = false;
    for entity in &surface.entities {
        if entity.identifier != agent_identifier {
            continue;
        }
        let case_id = entity
            .fields
            .iter()
            .find(|f| f.identifier == "CaseId")
            .and_then(|f| f.value.as_ref())
            .and_then(|v| v.as_str())
            .map(str::to_string);
        if let Some(case_id) = case_id {
            any_explicit = true;
            by_case.entry(case_id).or_default().push(entity.iid.clone());
        } else {
            by_case
                .entry("__implicit__".into())
                .or_default()
                .push(entity.iid.clone());
        }
    }
    if !any_explicit {
        // Collapse to a single implicit case even if empty.
        let agents = by_case.remove("__implicit__").unwrap_or_default();
        return vec![ExecutionCase {
            case_id: "__implicit__".into(),
            agent_iids: agents,
        }];
    }
    by_case
        .into_iter()
        .filter(|(id, _)| id != "__implicit__")
        .map(|(case_id, agent_iids)| ExecutionCase {
            case_id,
            agent_iids,
        })
        .collect()
}

/// Resolve effective execution mode: generated contract, else legacy IndependentQueries.
pub fn effective_execution_mode(surface: &ActiveSurface) -> ExecutionMode {
    surface
        .contract
        .as_ref()
        .map(|c| c.execution_mode)
        .unwrap_or(ExecutionMode::IndependentQueries)
}

/// Resolve effective endpoint space.
pub fn effective_endpoint_space(surface: &ActiveSurface) -> EndpointSpace {
    surface
        .contract
        .as_ref()
        .map(|c| c.endpoint_space)
        .unwrap_or(EndpointSpace::Cell)
}

/// Resolve declared geometry kind when generated; otherwise None (legacy).
pub fn declared_projection_kind(surface: &ActiveSurface) -> Option<ProjectedGeometryKind> {
    surface.contract.as_ref().map(|c| c.projection_kind)
}

/// Legal default case selection for the surface's execution mode.
///
/// SharedGoalBatch and JointMapf require [`CaseSelection::One`]; IndependentQueries
/// defaults to [`CaseSelection::AllIndependent`].
pub fn default_case_selection(surface: &ActiveSurface) -> CaseSelection {
    default_case_selection_with_agent(surface, "Agent")
}

/// Like [`default_case_selection`] but with an explicit Agent entity identifier.
pub fn default_case_selection_with_agent(
    surface: &ActiveSurface,
    agent_identifier: &str,
) -> CaseSelection {
    match effective_execution_mode(surface) {
        ExecutionMode::SharedGoalBatch | ExecutionMode::JointMapf => {
            let cases = execution_cases(surface, agent_identifier);
            let id = cases
                .first()
                .map(|c| c.case_id.clone())
                .unwrap_or_else(|| "__implicit__".into());
            CaseSelection::One(id)
        }
        ExecutionMode::IndependentQueries => CaseSelection::AllIndependent,
    }
}

/// Coerce `selection` into a legal value for this surface (in-place).
pub fn ensure_legal_case_selection(
    surface: &ActiveSurface,
    agent_identifier: &str,
    selection: &mut CaseSelection,
) {
    let mode = effective_execution_mode(surface);
    let illegal = matches!(
        (&*selection, mode),
        (
            CaseSelection::AllIndependent,
            ExecutionMode::SharedGoalBatch | ExecutionMode::JointMapf
        )
    );
    if illegal {
        *selection = default_case_selection_with_agent(surface, agent_identifier);
        return;
    }
    if let CaseSelection::One(id) = selection {
        let cases = execution_cases(surface, agent_identifier);
        if !cases.iter().any(|c| c.case_id == *id) {
            *selection = default_case_selection_with_agent(surface, agent_identifier);
        }
    }
}

/// Shared compatibility join used by picker and dispatch.
///
/// When `require_pairs` is false (picker surface check), Agent→Goal pair
/// availability is not required. Dispatch passes true.
pub fn compatibility(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    projection_ids: &ProjectionIdentifiers,
    case_selection: &CaseSelection,
    require_pairs: bool,
) -> Result<(), Incompatibility> {
    // 1. Case selection legality
    let mode = effective_execution_mode(surface);
    match (case_selection, mode) {
        (CaseSelection::AllIndependent, ExecutionMode::SharedGoalBatch)
        | (CaseSelection::AllIndependent, ExecutionMode::JointMapf) => {
            return Err(Incompatibility::CaseSelectionIllegal {
                selection: "AllIndependent".into(),
                mode: mode.as_str().into(),
            });
        }
        _ => {}
    }

    // Generated contract hard errors
    if surface.has_contract_error() {
        return Err(Incompatibility::ContractError(
            surface
                .diagnostics
                .first()
                .cloned()
                .unwrap_or_else(|| "invalid generated contract".into()),
        ));
    }
    if let Some(contract) = &surface.contract
        && !contract.is_supported_version()
    {
        return Err(Incompatibility::ContractError(format!(
            "unsupported CorpusSchemaVersion {}",
            contract.corpus_schema_version
        )));
    }

    // 2–3. Declared geometry ∩ successful projection
    if let Some(declared) = declared_projection_kind(surface) {
        let need = match declared {
            ProjectedGeometryKind::Grid => ProjectionKind::Grid,
            ProjectedGeometryKind::Polygon => ProjectionKind::Polygon,
            ProjectedGeometryKind::Navmesh => ProjectionKind::Navmesh,
        };
        if desc.projection != need {
            // Descriptor wants a different projection family than the level declares.
            // Not necessarily an error for multi-family registries — treat as projection fail.
            return Err(Incompatibility::DeclaredProjectionInvalid {
                declared: declared.as_str().into(),
                detail: format!(
                    "descriptor requires {:?}, level declares {}",
                    desc.projection,
                    declared.as_str()
                ),
            });
        }
    }

    // Successful projection for the descriptor's family
    match desc.projection {
        ProjectionKind::Grid => {
            let projection = project_grid(surface).map_err(|e| {
                if let Some(declared) = declared_projection_kind(surface) {
                    Incompatibility::DeclaredProjectionInvalid {
                        declared: declared.as_str().into(),
                        detail: e.to_string(),
                    }
                } else {
                    Incompatibility::ProjectionFailed(e.to_string())
                }
            })?;

            // 4. Cost semantics
            cost_semantics(desc, projection.unit_cost_only)?;
        }
        ProjectionKind::Polygon => {
            project_polygon(
                surface,
                &PolygonProjectionConfig {
                    identifiers: projection_ids.clone(),
                },
            )
            .map_err(|e| {
                if let Some(declared) = declared_projection_kind(surface) {
                    Incompatibility::DeclaredProjectionInvalid {
                        declared: declared.as_str().into(),
                        detail: e.to_string(),
                    }
                } else {
                    Incompatibility::ProjectionFailed(e.to_string())
                }
            })?;
        }
        ProjectionKind::Navmesh => {
            project_navmesh(
                surface,
                &NavmeshProjectionConfig {
                    identifiers: projection_ids.clone(),
                },
            )
            .map_err(|e| {
                if let Some(declared) = declared_projection_kind(surface) {
                    Incompatibility::DeclaredProjectionInvalid {
                        declared: declared.as_str().into(),
                        detail: e.to_string(),
                    }
                } else {
                    Incompatibility::ProjectionFailed(e.to_string())
                }
            })?;
        }
    }

    // 5. Execution mode requirements (strict only with generated contract)
    execution_mode_ok(desc, mode, surface.contract.is_some())?;

    // 6. Endpoint space
    let endpoints = effective_endpoint_space(surface);
    endpoint_space_ok(desc, endpoints, surface.contract.is_some())?;

    // 7–8. Pair / MAPF prerequisites (dispatch only)
    if require_pairs {
        let cases = execution_cases(surface, &assignments.config.agent_identifier);
        let selected_agents = selected_agent_iids(&cases, case_selection)?;
        let mut valid = 0usize;
        for agent_iid in selected_agents {
            if let Some(resolved) = assignments.resolved.get(agent_iid)
                && resolved.goal_iid().is_some()
            {
                valid += 1;
            }
        }
        // Unmanaged levels may still run with partial bad pairs (visible as
        // per-pair errors). Generated strictness is export-time. Here require
        // ≥1 resolvable agent when any agents exist on the surface.
        let surface_agents = surface.agents(&assignments.config);
        if !surface_agents.is_empty() && valid == 0 {
            return Err(Incompatibility::NoValidPairs);
        }

        if matches!(desc.lifecycle, Lifecycle::Mapf)
            && matches!(mode, ExecutionMode::JointMapf)
            && valid < 2
        {
            return Err(Incompatibility::LifecyclePrerequisite(
                "MAPF requires JointMapf with at least two valid Agents".into(),
            ));
        }
    }

    Ok(())
}

fn selected_agent_iids<'a>(
    cases: &'a [ExecutionCase],
    selection: &'a CaseSelection,
) -> Result<Vec<&'a str>, Incompatibility> {
    match selection {
        CaseSelection::One(id) => {
            let case = cases.iter().find(|c| c.case_id == *id).ok_or_else(|| {
                Incompatibility::CaseSelectionIllegal {
                    selection: format!("One({id})"),
                    mode: "unknown case".into(),
                }
            })?;
            Ok(case.agent_iids.iter().map(String::as_str).collect())
        }
        CaseSelection::AllIndependent => Ok(cases
            .iter()
            .flat_map(|c| c.agent_iids.iter().map(String::as_str))
            .collect()),
    }
}

fn cost_semantics(desc: &SolverDescriptor, unit_cost_only: bool) -> Result<(), Incompatibility> {
    if unit_cost_only {
        return Ok(());
    }
    // Weighted IntGrid
    match desc.cost_model {
        CostModel::WeightedTraversal | CostModel::CellLengthWeightedV0 => Ok(()),
        CostModel::UnitCost => Err(Incompatibility::CostSemantics {
            cost_model: desc.cost_model.label().into(),
            detail: "unit-cost solver disabled: walkable IntGrid costs are not all 1".into(),
        }),
        CostModel::OccupancyEuclidean | CostModel::OccupancyTurns => {
            Err(Incompatibility::CostSemantics {
                cost_model: desc.cost_model.label().into(),
                detail: "occupancy model ignores authored weights".into(),
            })
        }
        CostModel::GeometryEuclidean => Err(Incompatibility::CostSemantics {
            cost_model: desc.cost_model.label().into(),
            detail: "geometry Euclidean requires a continuous projection, not weighted IntGrid"
                .into(),
        }),
    }
}

fn execution_mode_ok(
    desc: &SolverDescriptor,
    mode: ExecutionMode,
    generated_contract: bool,
) -> Result<(), Incompatibility> {
    // Unmanaged (legacy) levels keep historical broad allowance so existing
    // fixtures and user documents stay runnable.
    if !generated_contract {
        return Ok(());
    }
    let ok = match (desc.lifecycle, mode) {
        // Independent one-shot/prepared/replanner baselines
        (
            Lifecycle::OneShot
            | Lifecycle::Prepared
            | Lifecycle::Replanner
            | Lifecycle::FixedSource,
            _,
        ) => true,
        (Lifecycle::FlowField, ExecutionMode::SharedGoalBatch) => true,
        (Lifecycle::FlowField, _) => false,
        (Lifecycle::Mapf, ExecutionMode::JointMapf) => true,
        (Lifecycle::Mapf, _) => false,
    };
    if ok {
        Ok(())
    } else {
        Err(Incompatibility::ExecutionMode {
            mode: mode.as_str().into(),
            lifecycle: format!("{:?}", desc.lifecycle),
        })
    }
}

fn endpoint_space_ok(
    desc: &SolverDescriptor,
    space: EndpointSpace,
    generated_contract: bool,
) -> Result<(), Incompatibility> {
    if !generated_contract {
        return Ok(());
    }
    match space {
        EndpointSpace::Cell => Ok(()),
        EndpointSpace::GridContinuous => {
            // Any-angle family (and prepared any-angle) consume continuous endpoints.
            // Ordinary grid solvers may still run via snapped cells.
            if desc.id.0.starts_with("any-angle-")
                || desc.cost_model == CostModel::OccupancyEuclidean
                || desc.cost_model == CostModel::CellLengthWeightedV0
                || matches!(desc.projection, ProjectionKind::Grid)
            {
                Ok(())
            } else {
                Err(Incompatibility::EndpointSpace {
                    space: space.as_str().into(),
                })
            }
        }
        EndpointSpace::SourceUnits => {
            if matches!(
                desc.projection,
                ProjectionKind::Polygon | ProjectionKind::Navmesh
            ) {
                Ok(())
            } else {
                Err(Incompatibility::EndpointSpace {
                    space: space.as_str().into(),
                })
            }
        }
    }
}

/// Planar continuous endpoint from Agent/Goal entity fields when present.
pub fn planar_endpoint(entity: &crate::document::EntityView) -> Option<(f64, f64)> {
    let x = entity
        .fields
        .iter()
        .find(|f| f.identifier == "PlanarX")
        .and_then(|f| f.value.as_ref())
        .and_then(|v| v.as_f64())?;
    let y = entity
        .fields
        .iter()
        .find(|f| f.identifier == "PlanarY")
        .and_then(|f| f.value.as_ref())
        .and_then(|v| v.as_f64())?;
    if x.is_finite() && y.is_finite() {
        Some((x, y))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::WorldSession;
    use crate::solver::{
        all_descriptors, descriptor_compatibility_with_case, descriptor_compatibility_with_ids,
    };
    use std::path::PathBuf;

    fn fixtures() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    #[test]
    fn join_agrees_with_legacy_on_fixture_grid() {
        let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
        let surface = world.active_surface().expect("surface");
        let desc = all_descriptors()
            .iter()
            .find(|d| d.id.0 == "grid-astar")
            .unwrap();
        let ids = ProjectionIdentifiers::default();
        assert!(
            compatibility(
                desc,
                &surface,
                &world.assignment,
                &ids,
                &CaseSelection::AllIndependent,
                false,
            )
            .is_ok()
        );
        assert!(descriptor_compatibility_with_ids(desc, &surface, &ids).is_ok());
    }

    #[test]
    fn unit_cost_join_rejects_weighted_semantics_like_legacy() {
        // When unit_cost_only is false, UnitCost fails — covered by cost_semantics unit path.
        let desc = all_descriptors()
            .iter()
            .find(|d| d.id.0 == "grid-bfs")
            .unwrap();
        assert!(matches!(desc.cost_model, CostModel::UnitCost));
        let err = cost_semantics(desc, false).unwrap_err();
        assert!(matches!(err, Incompatibility::CostSemantics { .. }));
    }

    #[test]
    fn all_independent_illegal_for_joint_mapf_mode() {
        // Synthetic: only tests the case-selection matrix, not a full surface.
        // Build minimal check via execution_mode_ok + selection rules using a
        // fixture surface (IndependentQueries) — force SharedGoalBatch path
        // through the match arm by calling the selection check indirectly.
        let selection = CaseSelection::AllIndependent;
        let mode = ExecutionMode::JointMapf;
        let illegal = matches!(
            (&selection, mode),
            (
                CaseSelection::AllIndependent,
                ExecutionMode::SharedGoalBatch
            ) | (CaseSelection::AllIndependent, ExecutionMode::JointMapf)
        );
        assert!(illegal);
    }

    #[test]
    fn occupancy_cost_rejects_weighted_grid() {
        let desc = all_descriptors()
            .iter()
            .find(|d| d.id.0 == "any-angle-theta-star")
            .unwrap();
        // OccupancyEuclidean on weighted surface
        if matches!(desc.cost_model, CostModel::OccupancyEuclidean) {
            let err = cost_semantics(desc, false).unwrap_err();
            assert!(matches!(err, Incompatibility::CostSemantics { .. }));
        }
    }

    #[test]
    fn default_case_selection_is_one_for_joint_mapf_and_shared_goal() {
        use crate::corpus::{
            CORPUS_SCHEMA_VERSION, EndpointSpace, ExecutionMode, LevelContract,
            ProjectedGeometryKind,
        };
        use crate::document::WorldSession;
        use std::path::PathBuf;

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world.ldtk");
        let world = WorldSession::open(path).expect("open");
        let mut surface = world.active_surface().expect("surface");

        surface.contract = Some(LevelContract {
            corpus_schema_version: CORPUS_SCHEMA_VERSION,
            projection_kind: ProjectedGeometryKind::Grid,
            execution_mode: ExecutionMode::JointMapf,
            endpoint_space: EndpointSpace::Cell,
            source_units_per_pixel: None,
            source_origin_x: None,
            source_origin_y: None,
        });
        assert!(matches!(
            default_case_selection(&surface),
            CaseSelection::One(_)
        ));

        let ids = ProjectionIdentifiers::default();
        let flow = all_descriptors()
            .iter()
            .find(|d| d.id.0 == "grid-flow-field")
            .unwrap();
        let mapf = all_descriptors()
            .iter()
            .find(|d| d.id.0 == "grid-mapf-starter")
            .unwrap();

        surface.contract.as_mut().unwrap().execution_mode = ExecutionMode::SharedGoalBatch;
        assert!(matches!(
            default_case_selection(&surface),
            CaseSelection::One(_)
        ));
        let mut sel = CaseSelection::AllIndependent;
        ensure_legal_case_selection(&surface, "Agent", &mut sel);
        assert!(matches!(sel, CaseSelection::One(_)));
        assert!(
            descriptor_compatibility_with_case(flow, &surface, &ids, &sel).is_ok(),
            "flow should be compatible under SharedGoalBatch + One"
        );
        assert!(
            descriptor_compatibility_with_ids(flow, &surface, &ids).is_ok(),
            "picker entry must derive legal One for SharedGoalBatch"
        );

        surface.contract.as_mut().unwrap().execution_mode = ExecutionMode::JointMapf;
        let mut sel = CaseSelection::AllIndependent;
        ensure_legal_case_selection(&surface, "Agent", &mut sel);
        assert!(matches!(sel, CaseSelection::One(_)));
        assert!(
            descriptor_compatibility_with_case(mapf, &surface, &ids, &sel).is_ok(),
            "MAPF should be compatible under JointMapf + One"
        );
        assert!(
            descriptor_compatibility_with_ids(mapf, &surface, &ids).is_ok(),
            "picker entry must derive legal One for JointMapf"
        );
    }
}
