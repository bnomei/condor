//! Polygonal free-space solver adapters.
//!
//! Visibility Graph and Topological Fracture Search run one-shot. Continuous
//! shortest-path map is fixed-source prepared, keyed by Agent identity in the
//! session runtime when provided.

use std::collections::BTreeMap;

use condor_geometry::{
    continuous::PolygonPathfinder,
    polygonal::PolygonSearchRequest,
    shortest_path_map::{
        ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    },
    topological_fracture_search::TopologicalFractureSearch,
    visibility_graph::VisibilityGraph,
};

use super::SolverRuntime;
use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    level_pixel_route_points,
};
use crate::document::ActiveSurface;
use crate::projection::{PolygonProjection, entity_px_point2};

/// Dispatches polygon descriptors on a projected continuous scene.
///
/// One-shot solvers honor expansion budget; the CSP map path uses fixed-source
/// preprocess/query and does not accept a query budget. Routes are level pixels.
/// With `runtime`, CSP maps are reused under `runtime.fixed_source_maps`.
pub(crate) fn run_polygon(
    desc: &SolverDescriptor,
    projection: &PolygonProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
) -> Result<super::RunReport, String> {
    match desc.id.0 {
        "polygon-visibility-graph" => {
            run_online(desc, projection, surface, pairs, settings, VisibilityGraph)
        }
        "polygon-topological-fracture-search" => run_online(
            desc,
            projection,
            surface,
            pairs,
            settings,
            TopologicalFractureSearch,
        ),
        "polygon-continuous-shortest-path-map" => {
            run_csp(desc, projection, surface, pairs, runtime)
        }
        other => Err(format!("not a polygon adapter: {other}")),
    }
}

fn run_online(
    desc: &SolverDescriptor,
    projection: &PolygonProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    solver: impl PolygonPathfinder,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((_, _, goal_iid)) => {
                let Some(agent) = surface.entities.iter().find(|e| e.iid == *agent_iid) else {
                    agents.insert(
                        agent_iid.clone(),
                        AgentOutcome::Error {
                            stage: "entity".into(),
                            message: "agent missing".into(),
                        },
                    );
                    continue;
                };
                let Some(goal) = surface.entities.iter().find(|e| e.iid == *goal_iid) else {
                    agents.insert(
                        agent_iid.clone(),
                        AgentOutcome::Error {
                            stage: "entity".into(),
                            message: "goal missing".into(),
                        },
                    );
                    continue;
                };
                let request =
                    PolygonSearchRequest::new(entity_px_point2(agent), entity_px_point2(goal))
                        .with_budget(settings.budget_expansions.map_or(
                            condor_grid::SearchBudget::UNLIMITED,
                            condor_grid::SearchBudget::max_expansions,
                        ));
                match solver.search(&projection.scene, request) {
                    Ok(outcome) if outcome.is_found() => {
                        let path = outcome.path().expect("found");
                        AgentOutcome::Found {
                            route: level_pixel_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: Some(outcome.visited_nodes()),
                        }
                    }
                    Ok(outcome) => AgentOutcome::NoPath {
                        visits: Some(outcome.visited_nodes()),
                    },
                    Err(err) => AgentOutcome::Error {
                        stage: "search".into(),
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
        vec![format!("obstacles={}", projection.obstacle_count)],
    ))
}

fn run_csp(
    desc: &SolverDescriptor,
    projection: &PolygonProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    runtime: Option<&mut SolverRuntime>,
) -> Result<super::RunReport, String> {
    // Fixed-source cache keyed by Agent/source identity; source movement bumps
    // the input revision and clears the session runtime.
    let mut local_maps = BTreeMap::new();
    let maps = match runtime {
        Some(runtime) => &mut runtime.fixed_source_maps,
        None => &mut local_maps,
    };
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((_, _, goal_iid)) => {
                let Some(agent) = surface.entities.iter().find(|e| e.iid == *agent_iid) else {
                    agents.insert(
                        agent_iid.clone(),
                        AgentOutcome::Error {
                            stage: "entity".into(),
                            message: "agent missing".into(),
                        },
                    );
                    continue;
                };
                let Some(goal) = surface.entities.iter().find(|e| e.iid == *goal_iid) else {
                    agents.insert(
                        agent_iid.clone(),
                        AgentOutcome::Error {
                            stage: "entity".into(),
                            message: "goal missing".into(),
                        },
                    );
                    continue;
                };
                if !maps.contains_key(agent_iid) {
                    match ContinuousShortestPathMap
                        .preprocess(&projection.scene, entity_px_point2(agent))
                    {
                        Ok(map) => {
                            maps.insert(agent_iid.clone(), map);
                        }
                        Err(err) => {
                            agents.insert(
                                agent_iid.clone(),
                                AgentOutcome::Error {
                                    stage: "build".into(),
                                    message: err.to_string(),
                                },
                            );
                            continue;
                        }
                    }
                }
                let map = maps.get(agent_iid).expect("map");
                match map.query(entity_px_point2(goal)) {
                    Ok(outcome) if outcome.is_found() => {
                        let path = outcome.path().expect("found");
                        AgentOutcome::Found {
                            route: level_pixel_route_points(path.points()),
                            cost: PathCostValue::Float(path.cost()),
                            visits: Some(outcome.visited_nodes()),
                        }
                    }
                    Ok(outcome) => AgentOutcome::NoPath {
                        visits: Some(outcome.visited_nodes()),
                    },
                    Err(err) => AgentOutcome::Error {
                        stage: "query".into(),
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
        vec!["fixed-source".into()],
    ))
}
