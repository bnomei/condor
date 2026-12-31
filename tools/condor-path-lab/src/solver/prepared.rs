//! Prepared grid, flow-field, and prepared any-angle adapters.
//!
//! When a [`SolverRuntime`] is supplied, preprocess results are cached by
//! descriptor (and HPA* cluster marker or flow Goal key) for the current input
//! revision. Cold calls without runtime rebuild every time.

use std::collections::BTreeMap;

use condor_grid::{
    AnyAngleSearchRequest, FlowFieldBuilder, HPAStarBuilder, HierarchicalGridBuilder,
    JpsPlusBuilder, Point2, PreparedAnyAngleGridBuilder, PreparedGridSearch,
    PreprocessedGridBuilder, SearchRequest, StaticPreparedGridBuilder, SubgoalGraphBuilder,
};

use super::SolverRuntime;
use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, batch_from_agents,
    grid_route_points, planar_endpoint, planar_route_points,
};
use crate::document::ActiveSurface;
use crate::projection::GridProjection;

/// Runs prepared grid search, flow-field sampling, or prepared any-angle.
///
/// Descriptors: static prepared A*, HPA*, JPS+, subgoal graph, flow field, and
/// prepared any-angle. Session cache side effects: inserts into
/// `prepared_grids`, `prepared_any_angle`, or goal-keyed `flow_fields` when
/// `runtime` is `Some`. Flow sampling uses `settings.flow_max_steps`; HPA*
/// uses `hpa_cluster_size` as a cache invalidation marker.
pub(crate) fn run_prepared(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
    surface: &ActiveSurface,
) -> Result<super::RunReport, String> {
    match desc.id.0 {
        "grid-static-prepared" if runtime.is_some() => {
            let runtime = runtime.expect("checked");
            if let std::collections::btree_map::Entry::Vacant(entry) =
                runtime.prepared_grids.entry(desc.id)
            {
                let prepared = StaticPreparedGridBuilder::new()
                    .preprocess(&projection.grid)
                    .map_err(|err| err.to_string())?;
                entry.insert(("default".into(), Box::new(prepared)));
            }
            let prepared = &runtime.prepared_grids.get(&desc.id).expect("inserted").1;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-static-prepared" => {
            let prepared = StaticPreparedGridBuilder::new()
                .preprocess(&projection.grid)
                .map_err(|e| e.to_string())?;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-hpa-star" if runtime.is_some() => {
            let runtime = runtime.expect("checked");
            let marker = format!("cluster-size={}", settings.hpa_cluster_size);
            if runtime
                .prepared_grids
                .get(&desc.id)
                .is_none_or(|(previous, _)| previous != &marker)
            {
                let builder = HPAStarBuilder::new(settings.hpa_cluster_size)
                    .map_err(|err| err.to_string())?;
                let prepared = HierarchicalGridBuilder::preprocess(&builder, &projection.grid)
                    .map_err(|err| err.to_string())?;
                runtime
                    .prepared_grids
                    .insert(desc.id, (marker, Box::new(prepared)));
            }
            let prepared = &runtime.prepared_grids.get(&desc.id).expect("inserted").1;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-hpa-star" => {
            let builder =
                HPAStarBuilder::new(settings.hpa_cluster_size).map_err(|e| e.to_string())?;
            let prepared = HierarchicalGridBuilder::preprocess(&builder, &projection.grid)
                .map_err(|e| e.to_string())?;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-jps-plus" if runtime.is_some() => {
            let runtime = runtime.expect("checked");
            if let std::collections::btree_map::Entry::Vacant(entry) =
                runtime.prepared_grids.entry(desc.id)
            {
                let prepared = JpsPlusBuilder::new()
                    .preprocess(&projection.grid)
                    .map_err(|err| err.to_string())?;
                entry.insert(("default".into(), Box::new(prepared)));
            }
            let prepared = &runtime.prepared_grids.get(&desc.id).expect("inserted").1;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-jps-plus" => {
            let prepared = JpsPlusBuilder::new()
                .preprocess(&projection.grid)
                .map_err(|e| e.to_string())?;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-subgoal-graph" if runtime.is_some() => {
            let runtime = runtime.expect("checked");
            if let std::collections::btree_map::Entry::Vacant(entry) =
                runtime.prepared_grids.entry(desc.id)
            {
                let prepared = SubgoalGraphBuilder::new()
                    .preprocess(&projection.grid)
                    .map_err(|err| err.to_string())?;
                entry.insert(("default".into(), Box::new(prepared)));
            }
            let prepared = &runtime.prepared_grids.get(&desc.id).expect("inserted").1;
            run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))
        }
        "grid-subgoal-graph" => {
            let prepared = SubgoalGraphBuilder::new()
                .preprocess(&projection.grid)
                .map_err(|e| e.to_string())?;
            let notes = vec![format!("subgoals={}", prepared.subgoal_count())];
            let mut report =
                run_prepared_grid_search(desc, pairs, settings, |req| prepared.search(req))?;
            report.native_notes.extend(notes);
            Ok(report)
        }
        "grid-flow-field" => run_flow_field(desc, projection, pairs, settings, runtime),
        "any-angle-prepared" if runtime.is_some() => {
            let runtime = runtime.expect("checked");
            if runtime.prepared_any_angle.is_none() {
                runtime.prepared_any_angle = Some(
                    PreparedAnyAngleGridBuilder::new()
                        .preprocess(&projection.grid)
                        .map_err(|err| err.to_string())?,
                );
            }
            let prepared = runtime.prepared_any_angle.as_ref().expect("just inserted");
            let mut agents = BTreeMap::new();
            for (agent_iid, pair) in pairs {
                let outcome = match pair {
                    Err(msg) => AgentOutcome::Error {
                        stage: "assignment".into(),
                        message: msg.clone(),
                    },
                    Ok((start, goal, goal_iid)) => {
                        let request = AnyAngleSearchRequest::new(
                            planar_or_center(surface, agent_iid, *start),
                            planar_or_center(surface, goal_iid, *goal),
                        )
                        .with_budget(expansion_budget(settings));
                        match prepared.search(request) {
                            Ok(outcome) if outcome.is_found() => {
                                let path = outcome.path().expect("found");
                                AgentOutcome::Found {
                                    route: planar_route_points(path.points()),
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
            Ok(batch_from_agents(desc.id, agents, vec![]))
        }
        "any-angle-prepared" => {
            let prepared = PreparedAnyAngleGridBuilder::new()
                .preprocess(&projection.grid)
                .map_err(|e| e.to_string())?;
            let mut agents = BTreeMap::new();
            for (agent_iid, pair) in pairs {
                let outcome = match pair {
                    Err(msg) => AgentOutcome::Error {
                        stage: "assignment".into(),
                        message: msg.clone(),
                    },
                    Ok((start, goal, goal_iid)) => {
                        let request = AnyAngleSearchRequest::new(
                            planar_or_center(surface, agent_iid, *start),
                            planar_or_center(surface, goal_iid, *goal),
                        )
                        .with_budget(expansion_budget(settings));
                        match prepared.search(request) {
                            Ok(outcome) if outcome.is_found() => {
                                let path = outcome.path().expect("found");
                                AgentOutcome::Found {
                                    route: planar_route_points(path.points()),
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
            Ok(batch_from_agents(desc.id, agents, vec![]))
        }
        other => Err(format!("not a prepared adapter: {other}")),
    }
}

fn run_prepared_grid_search(
    desc: &SolverDescriptor,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    mut search: impl FnMut(SearchRequest) -> condor_grid::SearchResult,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, _)) => match search(
                SearchRequest::new(*start, *goal).with_budget(expansion_budget(settings)),
            ) {
                Ok(outcome) if outcome.is_found() => {
                    let path = outcome.path().expect("found");
                    AgentOutcome::Found {
                        route: grid_route_points(path),
                        cost: PathCostValue::Int(path.cost() as u64),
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
            },
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(desc.id, agents, vec![]))
}

fn expansion_budget(settings: &SolverSettings) -> condor_grid::SearchBudget {
    settings.budget_expansions.map_or(
        condor_grid::SearchBudget::UNLIMITED,
        condor_grid::SearchBudget::max_expansions,
    )
}

fn planar_or_center(surface: &ActiveSurface, entity_iid: &str, cell: condor_grid::Point) -> Point2 {
    if let Some(entity) = surface.entities.iter().find(|e| e.iid == entity_iid)
        && let Some((x, y)) = planar_endpoint(entity)
    {
        return Point2::new(x, y);
    }
    Point2::new(cell.x as f64 + 0.5, cell.y as f64 + 0.5)
}

fn run_flow_field(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
) -> Result<super::RunReport, String> {
    if let Some(runtime) = runtime {
        return run_flow_field_with_cache(
            desc,
            projection,
            pairs,
            settings,
            &mut runtime.flow_fields,
        );
    }
    let mut fields = BTreeMap::new();
    run_flow_field_with_cache(desc, projection, pairs, settings, &mut fields)
}

fn run_flow_field_with_cache(
    desc: &SolverDescriptor,
    projection: &GridProjection,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    fields: &mut BTreeMap<String, condor_grid::PreparedFlowField>,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((start, goal, goal_iid)) => {
                let key = goal_iid.clone();
                if let std::collections::btree_map::Entry::Vacant(e) = fields.entry(key.clone()) {
                    match FlowFieldBuilder::new().preprocess(&projection.grid, *goal) {
                        Ok(field) => {
                            e.insert(field);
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
                let field = fields.get(&key).expect("just inserted");
                match field.sample_path_limited(*start, settings.flow_max_steps) {
                    Ok(outcome) if outcome.is_found() => {
                        let path = outcome.path().expect("found");
                        AgentOutcome::Found {
                            route: grid_route_points(path),
                            cost: PathCostValue::Int(path.cost() as u64),
                            visits: Some(outcome.visited_nodes()),
                        }
                    }
                    Ok(outcome) => AgentOutcome::NoPath {
                        visits: Some(outcome.visited_nodes()),
                    },
                    Err(err) => AgentOutcome::Error {
                        stage: "sample".into(),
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
        vec!["flow-field: uniform-cost four-way".into()],
    ))
}
