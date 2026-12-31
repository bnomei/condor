//! Navmesh solver adapters including TRA* cache policies and Polyanya.
//!
//! One-shot Channel Search, TA*, and Polyanya search each query cold. TRA*
//! keeps a session-bound prepared owner selected by [`TraCachePolicy`].

use std::collections::BTreeMap;

use condor_navmesh::{
    ChannelSearch, NavmeshPathfinder, NavmeshQuery, NavmeshSearchResult, Point2, Polyanya,
    PreparedNavmeshBuilder, PreparedTRAStar, PreparedTRAStarPortalTransitionCache,
    PreparedTRAStarWaypointDatabaseAdaptiveLru, PreparedTRAStarWaypointDatabaseCostAwareEviction,
    PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold,
    PreparedTRAStarWaypointDatabaseFixedDemotionRule,
    PreparedTRAStarWaypointDatabaseFixedPromotionRule, PreparedTRAStarWaypointDatabaseLazyQuery,
    PreparedTRAStarWaypointDatabasePolicyProfile, PreparedTRAStarWaypointDatabaseStatic,
    PreparedTRAStarWaypointDatabaseTwoTierLru, TAStar, TRAStarBuilder,
    TRAStarPortalTransitionCacheBuilder, TRAStarWaypointDatabaseAdaptiveLruBuilder,
    TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfileBuilder, TRAStarWaypointDatabaseStaticBuilder,
    TRAStarWaypointDatabaseTwoTierLruBuilder,
};

use super::SolverRuntime;
use super::{
    AgentOutcome, AgentPair, PathCostValue, SolverDescriptor, SolverSettings, TraCachePolicy,
    batch_from_agents, level_pixel_route_points,
};
use crate::document::ActiveSurface;
use crate::projection::{NavmeshProjection, entity_px_point2};

/// Dispatches navmesh descriptors: Channel Search, TA*, Polyanya, or TRA*.
///
/// Endpoints are level-pixel entity pivots. When `runtime` is present, TRA*
/// reuses or rebuilds [`TraRuntime`] under `runtime.tra` when the cache policy
/// changes. Returns Euclidean float costs and level-pixel routes.
pub(crate) fn run_navmesh(
    desc: &SolverDescriptor,
    projection: &NavmeshProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
) -> Result<super::RunReport, String> {
    match desc.id.0 {
        "navmesh-channel-search" => {
            run_static(desc, projection, surface, pairs, settings, ChannelSearch)
        }
        "navmesh-ta-star" => run_static(desc, projection, surface, pairs, settings, TAStar),
        "navmesh-polyanya" => run_static(desc, projection, surface, pairs, settings, Polyanya),
        "navmesh-tra-star" => run_tra(desc, projection, surface, pairs, settings, runtime),
        other => Err(format!("not a navmesh adapter: {other}")),
    }
}

/// Session-owned prepared TRA* (and optional waypoint/portal cache) for navmesh.
///
/// Built from [`TraCachePolicy`]; held on [`SolverRuntime::tra`] and cleared
/// when the document input revision changes or policy switches.
pub(crate) enum TraRuntime {
    None(PreparedTRAStar),
    PortalTransitionEager(PreparedTRAStarPortalTransitionCache),
    WaypointStatic(PreparedTRAStarWaypointDatabaseStatic),
    WaypointLazyQuery(PreparedTRAStarWaypointDatabaseLazyQuery),
    WaypointAdaptiveLru(PreparedTRAStarWaypointDatabaseAdaptiveLru),
    WaypointTwoTierLru(PreparedTRAStarWaypointDatabaseTwoTierLru),
    WaypointCostAwareEviction(PreparedTRAStarWaypointDatabaseCostAwareEviction),
    WaypointFixedAdmissionThreshold(PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold),
    WaypointFixedPromotionRule(PreparedTRAStarWaypointDatabaseFixedPromotionRule),
    WaypointFixedDemotionRule(PreparedTRAStarWaypointDatabaseFixedDemotionRule),
    WaypointPolicyProfileV1(PreparedTRAStarWaypointDatabasePolicyProfile),
}

impl TraRuntime {
    fn policy(&self) -> TraCachePolicy {
        match self {
            Self::None(_) => TraCachePolicy::None,
            Self::PortalTransitionEager(_) => TraCachePolicy::PortalTransitionEager,
            Self::WaypointStatic(_) => TraCachePolicy::WaypointStatic,
            Self::WaypointLazyQuery(_) => TraCachePolicy::WaypointLazyQuery,
            Self::WaypointAdaptiveLru(_) => TraCachePolicy::WaypointAdaptiveLru,
            Self::WaypointTwoTierLru(_) => TraCachePolicy::WaypointTwoTierLru,
            Self::WaypointCostAwareEviction(_) => TraCachePolicy::WaypointCostAwareEviction,
            Self::WaypointFixedAdmissionThreshold(_) => {
                TraCachePolicy::WaypointFixedAdmissionThreshold
            }
            Self::WaypointFixedPromotionRule(_) => TraCachePolicy::WaypointFixedPromotionRule,
            Self::WaypointFixedDemotionRule(_) => TraCachePolicy::WaypointFixedDemotionRule,
            Self::WaypointPolicyProfileV1(_) => TraCachePolicy::WaypointPolicyProfileV1,
        }
    }

    fn build(navmesh: &condor_navmesh::Navmesh, policy: TraCachePolicy) -> Result<Self, String> {
        match policy {
            TraCachePolicy::None => TRAStarBuilder.preprocess(navmesh).map(Self::None),
            TraCachePolicy::PortalTransitionEager => TRAStarPortalTransitionCacheBuilder
                .preprocess(navmesh)
                .map(Self::PortalTransitionEager),
            TraCachePolicy::WaypointStatic => TRAStarWaypointDatabaseStaticBuilder
                .preprocess(navmesh)
                .map(Self::WaypointStatic),
            TraCachePolicy::WaypointLazyQuery => TRAStarWaypointDatabaseLazyQueryBuilder
                .preprocess(navmesh)
                .map(Self::WaypointLazyQuery),
            TraCachePolicy::WaypointAdaptiveLru => TRAStarWaypointDatabaseAdaptiveLruBuilder
                .preprocess(navmesh)
                .map(Self::WaypointAdaptiveLru),
            TraCachePolicy::WaypointTwoTierLru => TRAStarWaypointDatabaseTwoTierLruBuilder
                .preprocess(navmesh)
                .map(Self::WaypointTwoTierLru),
            TraCachePolicy::WaypointCostAwareEviction => {
                TRAStarWaypointDatabaseCostAwareEvictionBuilder
                    .preprocess(navmesh)
                    .map(Self::WaypointCostAwareEviction)
            }
            TraCachePolicy::WaypointFixedAdmissionThreshold => {
                TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
                    .preprocess(navmesh)
                    .map(Self::WaypointFixedAdmissionThreshold)
            }
            TraCachePolicy::WaypointFixedPromotionRule => {
                TRAStarWaypointDatabaseFixedPromotionRuleBuilder
                    .preprocess(navmesh)
                    .map(Self::WaypointFixedPromotionRule)
            }
            TraCachePolicy::WaypointFixedDemotionRule => {
                TRAStarWaypointDatabaseFixedDemotionRuleBuilder
                    .preprocess(navmesh)
                    .map(Self::WaypointFixedDemotionRule)
            }
            TraCachePolicy::WaypointPolicyProfileV1 => {
                TRAStarWaypointDatabasePolicyProfileBuilder::default()
                    .preprocess(navmesh)
                    .map(Self::WaypointPolicyProfileV1)
            }
        }
        .map_err(|err| err.to_string())
    }

    fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        match self {
            Self::None(map) => map.search(query),
            Self::PortalTransitionEager(map) => map.search(query),
            Self::WaypointStatic(map) => map.search(query),
            Self::WaypointLazyQuery(map) => map.search(query),
            Self::WaypointAdaptiveLru(map) => map.search(query),
            Self::WaypointTwoTierLru(map) => map.search(query),
            Self::WaypointCostAwareEviction(map) => map.search(query),
            Self::WaypointFixedAdmissionThreshold(map) => map.search(query),
            Self::WaypointFixedPromotionRule(map) => map.search(query),
            Self::WaypointFixedDemotionRule(map) => map.search(query),
            Self::WaypointPolicyProfileV1(map) => map.search(query),
        }
    }
}

impl std::fmt::Debug for TraRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TraRuntime")
            .field(&self.policy().label())
            .finish()
    }
}

fn run_static(
    desc: &SolverDescriptor,
    projection: &NavmeshProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    solver: impl NavmeshPathfinder,
) -> Result<super::RunReport, String> {
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((_, _, goal_iid)) => match endpoints(surface, agent_iid, goal_iid) {
                Err(msg) => AgentOutcome::Error {
                    stage: "entity".into(),
                    message: msg,
                },
                Ok((start, goal)) => {
                    let query = NavmeshQuery::new(start, goal).with_budget(
                        settings.budget_expansions.map_or(
                            condor_grid::SearchBudget::UNLIMITED,
                            condor_grid::SearchBudget::max_expansions,
                        ),
                    );
                    match solver.search(&projection.navmesh, query) {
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
            },
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(
        desc.id,
        agents,
        vec![format!(
            "cells={} portals={}",
            projection.cell_count, projection.portal_count
        )],
    ))
}

fn run_tra(
    desc: &SolverDescriptor,
    projection: &NavmeshProjection,
    surface: &ActiveSurface,
    pairs: &[AgentPair],
    settings: &SolverSettings,
    runtime: Option<&mut SolverRuntime>,
) -> Result<super::RunReport, String> {
    let policy = settings.tra_cache_policy;
    let mut local_cache = None;
    let cache: &mut Option<TraRuntime> = match runtime {
        Some(runtime) => &mut runtime.tra,
        None => &mut local_cache,
    };
    if cache
        .as_ref()
        .is_none_or(|cached| cached.policy() != policy)
    {
        *cache = Some(TraRuntime::build(&projection.navmesh, policy)?);
    }
    let prepared = cache.as_ref().expect("just built");
    let mut agents = BTreeMap::new();
    for (agent_iid, pair) in pairs {
        let outcome = match pair {
            Err(msg) => AgentOutcome::Error {
                stage: "assignment".into(),
                message: msg.clone(),
            },
            Ok((_, _, goal_iid)) => match endpoints(surface, agent_iid, goal_iid) {
                Err(msg) => AgentOutcome::Error {
                    stage: "entity".into(),
                    message: msg,
                },
                Ok((start, goal)) => match prepared.search(
                    NavmeshQuery::new(start, goal).with_budget(settings.budget_expansions.map_or(
                        condor_grid::SearchBudget::UNLIMITED,
                        condor_grid::SearchBudget::max_expansions,
                    )),
                ) {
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
                },
            },
        };
        agents.insert(agent_iid.clone(), outcome);
    }
    Ok(batch_from_agents(
        desc.id,
        agents,
        vec![format!("cache_policy={}", policy.label())],
    ))
}

fn endpoints(
    surface: &ActiveSurface,
    agent_iid: &str,
    goal_iid: &str,
) -> Result<(Point2, Point2), String> {
    let agent = surface
        .entities
        .iter()
        .find(|e| e.iid == agent_iid)
        .ok_or_else(|| "agent missing".to_string())?;
    let goal = surface
        .entities
        .iter()
        .find(|e| e.iid == goal_iid)
        .ok_or_else(|| "goal missing".to_string())?;
    Ok((entity_px_point2(agent), entity_px_point2(goal)))
}
