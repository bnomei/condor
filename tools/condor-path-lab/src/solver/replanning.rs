//! D* Lite, LPA*, and Field D* adapters.
//!
//! With session runtime, each Agent keeps a discrete or interpolated replanner
//! owner keyed by (descriptor, Agent iid) and a start→Goal marker; Goal changes
//! reinitialize, cell deltas update owners in place via the session.

use std::collections::BTreeMap;

use condor_grid::{
    GridReplanner, InterpolatedGridReplanner, InterpolatedPathOutcome, InterpolatedSearchRequest,
    Point2, SearchRequest,
    algorithms::{
        d_star_lite::DStarLite, field_d_star::FieldDStar,
        lifelong_planning_astar::LifelongPlanningAStar,
    },
};

use super::SolverRuntime;
use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    grid_route_points, planar_endpoint, planar_route_points,
};
use crate::document::ActiveSurface;
use crate::projection::GridProjection;

/// Runs D* Lite, LPA*, or Field D* for each Agent→Goal pair.
///
/// When `runtime` is present, reuses session-cached replanners and calls
/// `replan` when the query marker is unchanged; otherwise initializes fresh.
/// Without runtime, always initializes. Field D* reports Found / Partial /
/// Fallback with interpolated float cost; discrete replanners report integer
/// traversal cost. Expansion budget is not applied (public replan API).
pub(crate) fn run_replanning(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    _settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
    surface: &ActiveSurface,
) -> Result<super::RunReport, String> {
    match desc.id.0 {
        "grid-d-star-lite" | "grid-lpa-star" if runtime.is_some() => {
            run_discrete_cached(desc, projection, pairs, runtime.expect("checked"))
        }
        "grid-d-star-lite" => run_discrete(desc, projection, pairs, |r| {
            let mut replanner = DStarLite::new();
            replanner.initialize(&projection.grid, r)
        }),
        "grid-lpa-star" => run_discrete(desc, projection, pairs, |r| {
            let mut replanner = LifelongPlanningAStar::new();
            replanner.initialize(&projection.grid, r)
        }),
        "grid-field-d-star" if runtime.is_some() => {
            run_field_d_cached(desc, projection, pairs, runtime.expect("checked"), surface)
        }
        "grid-field-d-star" => run_field_d(desc, projection, pairs, surface),
        other => Err(format!("not a replanning adapter: {other}")),
    }
}

fn run_discrete_cached(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    runtime: &mut SolverRuntime,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, goal_iid)) => {
                let marker = format!("{start:?}->{goal_iid}");
                let key = (desc.id, agent_iid.clone());
                let needs_initialize = runtime
                    .discrete_replanners
                    .get(&key)
                    .is_none_or(|(previous, _)| previous != &marker);
                let result = if needs_initialize {
                    let mut replanner: Box<dyn GridReplanner> = match desc.id.0 {
                        "grid-d-star-lite" => Box::new(DStarLite::new()),
                        "grid-lpa-star" => Box::new(LifelongPlanningAStar::new()),
                        _ => return Err(format!("not a discrete replanner: {}", desc.id)),
                    };
                    let result =
                        replanner.initialize(&projection.grid, SearchRequest::new(*start, *goal));
                    runtime.discrete_replanners.insert(key, (marker, replanner));
                    result
                } else {
                    runtime
                        .discrete_replanners
                        .get_mut(&key)
                        .expect("checked")
                        .1
                        .replan()
                };
                normalize_discrete(result)
            }
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(
        desc.id,
        agents,
        vec!["replanner=session-cache".into()],
    ))
}

fn run_discrete(
    desc: &SolverDescriptor,
    _projection: &GridProjection,
    pairs: &[AgentPair],
    mut init: impl FnMut(SearchRequest) -> condor_grid::SearchResult,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, _)) => normalize_discrete(init(SearchRequest::new(*start, *goal))),
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(desc.id, agents, vec![]))
}

fn normalize_discrete(result: condor_grid::SearchResult) -> AgentOutcome {
    match result {
        Ok(outcome) if outcome.is_found() => {
            let path = outcome.path().expect("found");
            AgentOutcome::Found {
                route: grid_route_points(path),
                cost: PathCostValue::Int(path.cost() as u64),
                visits: Some(outcome.stats().visited_nodes),
            }
        }
        Ok(outcome) => AgentOutcome::NoPath {
            visits: Some(outcome.stats().visited_nodes),
        },
        Err(err) => AgentOutcome::Error {
            stage: "replan".into(),
            message: err.to_string(),
        },
    }
}

fn run_field_d_cached(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    runtime: &mut SolverRuntime,
    surface: &ActiveSurface,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, goal_iid)) => {
                let marker = format!("{start:?}->{goal_iid}");
                let key = (desc.id, agent_iid.clone());
                let request = InterpolatedSearchRequest::new(
                    planar_or_center(surface, agent_iid, *start),
                    planar_or_center(surface, goal_iid, *goal),
                );
                let needs_initialize = runtime
                    .interpolated_replanners
                    .get(&key)
                    .is_none_or(|(previous, _)| previous != &marker);
                let result = if needs_initialize {
                    let mut replanner: Box<dyn InterpolatedGridReplanner> =
                        Box::new(FieldDStar::default());
                    let result = replanner.initialize(&projection.grid, request);
                    runtime
                        .interpolated_replanners
                        .insert(key, (marker, replanner));
                    result
                } else {
                    runtime
                        .interpolated_replanners
                        .get_mut(&key)
                        .expect("checked")
                        .1
                        .replan()
                };
                normalize_field(result)
            }
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(
        desc.id,
        agents,
        vec!["cost-model=cell-length-weighted-v0; replanner=session-cache".into()],
    ))
}

fn run_field_d(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    surface: &ActiveSurface,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, goal_iid)) => {
                let request = InterpolatedSearchRequest::new(
                    planar_or_center(surface, agent_iid, *start),
                    planar_or_center(surface, goal_iid, *goal),
                );
                let mut replanner = FieldDStar::default();
                match replanner.initialize(&projection.grid, request) {
                    Ok(outcome) => match outcome.path() {
                        Some(InterpolatedPathOutcome::Found(path)) => AgentOutcome::Found {
                            route: planar_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: Some(outcome.stats().visited_nodes),
                        },
                        Some(InterpolatedPathOutcome::PartialPath(path)) => AgentOutcome::Partial {
                            route: planar_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: outcome.stats().visited_nodes,
                            reason: "partial-path".into(),
                        },
                        Some(InterpolatedPathOutcome::Fallback(path)) => AgentOutcome::Fallback {
                            route: planar_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: outcome.stats().visited_nodes,
                            reason: "fallback".into(),
                        },
                        None => AgentOutcome::NoPath {
                            visits: Some(outcome.stats().visited_nodes),
                        },
                    },
                    Err(err) => AgentOutcome::Error {
                        stage: "initialize".into(),
                        message: err.to_string(),
                    },
                }
            }
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(
        desc.id,
        agents,
        vec!["cost-model=cell-length-weighted-v0".into()],
    ))
}

fn normalize_field(result: condor_grid::InterpolatedSearchResult) -> AgentOutcome {
    match result {
        Ok(outcome) => match outcome.path() {
            Some(InterpolatedPathOutcome::Found(path)) => AgentOutcome::Found {
                route: planar_route_points(path.points()),
                cost: PathCostValue::Float(path.cost()),
                visits: Some(outcome.stats().visited_nodes),
            },
            Some(InterpolatedPathOutcome::PartialPath(path)) => AgentOutcome::Partial {
                route: planar_route_points(path.points()),
                cost: PathCostValue::Float(path.cost()),
                visits: outcome.stats().visited_nodes,
                reason: "partial-path".into(),
            },
            Some(InterpolatedPathOutcome::Fallback(path)) => AgentOutcome::Fallback {
                route: planar_route_points(path.points()),
                cost: PathCostValue::Float(path.cost()),
                visits: outcome.stats().visited_nodes,
                reason: "fallback".into(),
            },
            None => AgentOutcome::NoPath {
                visits: Some(outcome.stats().visited_nodes),
            },
        },
        Err(err) => AgentOutcome::Error {
            stage: "replan".into(),
            message: err.to_string(),
        },
    }
}

fn planar_or_center(surface: &ActiveSurface, entity_iid: &str, cell: condor_grid::Point) -> Point2 {
    if let Some(entity) = surface.entities.iter().find(|e| e.iid == entity_iid)
        && let Some((x, y)) = planar_endpoint(entity)
    {
        return Point2::new(x, y);
    }
    Point2::new(cell.x as f64 + 0.5, cell.y as f64 + 0.5)
}
