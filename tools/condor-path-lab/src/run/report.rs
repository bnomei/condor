//! JSON profiles for headless solvers and previews.
//!
//! Agent rows summarize routes by step count. Level previews can also include
//! decision-specific data such as encoded walks, exact prices, and edit rounds.

use serde::Serialize;

use crate::solver::{AgentOutcome, BatchRunOutcome, PathCostValue, RunReport};

/// Schema id stamped into every headless run document.
pub const PROFILE_SCHEMA: &str = "condor-path-lab-run/v1";

/// Root document written to stdout for one headless solve pass.
#[derive(Debug, Clone, Serialize)]
pub struct RunDocument {
    /// Stable schema id ([`PROFILE_SCHEMA`]).
    pub schema: &'static str,
    /// Project file name, falling back to the display path if unavailable as UTF-8.
    pub project: String,
    /// Registry solver id or the id of the requested preview.
    pub solver: String,
    /// Per-selected-level profile rows in run order.
    pub levels: Vec<LevelProfile>,
    /// Aggregate counters for exit-code / strict checks.
    pub summary: RunSummary,
}

/// One level's compact profile row. Ranked previews encode walks as directions.
#[derive(Debug, Clone, Serialize)]
pub struct LevelProfile {
    /// LDtk level identifier.
    pub level: String,
    /// LDtk level iid.
    pub iid: String,
    /// Zero-based index in the session level list.
    pub index: usize,
    /// Batch outcome slug: `all_found`, `mixed`, `all_failed`, `skipped`, `incompatible`.
    pub outcome: String,
    /// Skip or incompatibility reason, or the first available outcome diagnostic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Set when a requested expansion budget could not be applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_disclosure: Option<String>,
    /// Wall-clock solve time for this level in milliseconds.
    pub solve_ms: f64,
    /// Reported Agents in iid order. A departure preview includes fixed traffic.
    pub agents: Vec<AgentProfile>,
    /// Editor decision. Exact prices are decimal strings under `preview`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<crate::solver::preview::Preview>,
    /// MAPF makespan when the joint planner reported one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapf_makespan: Option<usize>,
    /// MAPF sum-of-costs when the joint planner reported one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapf_sum_of_costs: Option<u64>,
}

/// Per-agent compact stats (no route polylines).
#[derive(Debug, Clone, Serialize)]
pub struct AgentProfile {
    /// Full LDtk entity iid.
    pub iid: String,
    /// Solver or preview status. `assigned` and `report` do not imply a route.
    pub status: String,
    /// Returned route segments, including explicit waits but not playback holds.
    /// Uses rank one for Yen and is null without a route.
    pub steps: Option<usize>,
    /// Solver cost as `f64`. Previews leave this null and report prices separately.
    pub cost: Option<f64>,
    /// Expansion/visit count when the solver reported one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visits: Option<usize>,
    /// Solver error, partial-path reason, or fallback reason when supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Aggregate counters across selected levels for strict exit checks.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RunSummary {
    /// Number of level rows absorbed (including skipped/incompatible).
    pub levels: usize,
    /// Successful batches, including previews that return reports rather than routes.
    pub all_found: usize,
    /// Mixed batches, including partial plans.
    pub mixed: usize,
    /// Failed batches, distinct from skips and incompatibilities.
    pub all_failed: usize,
    /// Levels skipped before dispatch, for example when an Agent filter misses.
    pub skipped: usize,
    /// Levels rejected by solver compatibility or preview dispatch.
    pub incompatible: usize,
    /// Agents with status `found`.
    pub agents_found: usize,
    /// Agents with status `no_path`, `no_rescue`, `error`, or `exhausted`.
    pub agents_failed: usize,
    /// Other statuses, including `partial`, `fallback`, `assigned`, and `report`.
    pub agents_other: usize,
}

impl RunSummary {
    /// Folds one level profile into the aggregate counters used by `--strict`.
    pub fn absorb_level(&mut self, level: &LevelProfile) {
        self.levels += 1;
        match level.outcome.as_str() {
            "all_found" => self.all_found += 1,
            "mixed" => self.mixed += 1,
            "all_failed" => self.all_failed += 1,
            "skipped" => self.skipped += 1,
            "incompatible" => self.incompatible += 1,
            _ => {}
        }
        for agent in &level.agents {
            match agent.status.as_str() {
                "found" => self.agents_found += 1,
                "no_path" | "no_rescue" | "error" | "exhausted" => self.agents_failed += 1,
                _ => self.agents_other += 1,
            }
        }
    }

    /// Strict mode accepts a nonempty set of `all_found` or `skipped` rows,
    /// including an entirely skipped selection. Agent counters do not decide it.
    pub fn all_selected_solved(&self) -> bool {
        self.levels > 0
            && self.mixed == 0
            && self.all_failed == 0
            && self.incompatible == 0
            && self.all_found + self.skipped == self.levels
    }
}

/// Summarizes a run report, omitting the `*` batch entry from Agent rows.
/// For a single Agent, the selected preview round supplies its visit count.
pub fn profile_from_report(
    report: &RunReport,
    level_identifier: &str,
    level_iid: &str,
    index: usize,
) -> LevelProfile {
    let mut agents: Vec<AgentProfile> = report
        .agents
        .iter()
        .filter(|(iid, _)| *iid != "*")
        .map(|(iid, outcome)| agent_profile(iid, outcome))
        .collect();
    agents.sort_by(|a, b| a.iid.cmp(&b.iid));
    if let [agent] = &mut agents[..]
        && let Some(round) = report.preview().and_then(|preview| preview.round())
    {
        agent.visits = round.visits();
    }

    LevelProfile {
        level: level_identifier.to_string(),
        iid: level_iid.to_string(),
        index,
        outcome: batch_outcome_slug(report.outcome),
        reason: first_error_reason(report),
        budget_disclosure: report.budget_disclosure.clone(),
        solve_ms: report.solve_ms,
        agents,
        preview: report.preview().cloned(),
        mapf_makespan: report.mapf_makespan,
        mapf_sum_of_costs: report.mapf_sum_of_costs,
    }
}

/// Level row when the run was skipped (no agents, empty filter match, …).
pub fn skipped_level(
    level_identifier: &str,
    level_iid: &str,
    index: usize,
    reason: impl Into<String>,
) -> LevelProfile {
    LevelProfile {
        level: level_identifier.to_string(),
        iid: level_iid.to_string(),
        index,
        outcome: "skipped".into(),
        reason: Some(reason.into()),
        budget_disclosure: None,
        solve_ms: 0.0,
        agents: Vec::new(),
        preview: None,
        mapf_makespan: None,
        mapf_sum_of_costs: None,
    }
}

/// Records a solver compatibility or preview request error without Agent rows.
pub fn incompatible_level(
    level_identifier: &str,
    level_iid: &str,
    index: usize,
    reason: impl Into<String>,
) -> LevelProfile {
    LevelProfile {
        level: level_identifier.to_string(),
        iid: level_iid.to_string(),
        index,
        outcome: "incompatible".into(),
        reason: Some(reason.into()),
        budget_disclosure: None,
        solve_ms: 0.0,
        agents: Vec::new(),
        preview: None,
        mapf_makespan: None,
        mapf_sum_of_costs: None,
    }
}

fn agent_profile(iid: &str, outcome: &AgentOutcome) -> AgentProfile {
    match outcome {
        AgentOutcome::Preview { preview, .. } => {
            use crate::solver::preview::{Cheapest, Decision};
            let status = match &preview.decision {
                Decision::Clearance(_) => "found",
                Decision::Invalid { .. } => "error",
                Decision::Impossible => "no_path",
                Decision::Bay {
                    scheduled: false, ..
                } => "assigned",
                Decision::Bay {
                    scheduled: true, ..
                } => "found",
                Decision::NoRescue => "no_rescue",
                Decision::Interchangeable { .. }
                | Decision::Departures(_)
                | Decision::Reroute(_) => {
                    unreachable!("shared MAPF report")
                }
                Decision::Order { .. } | Decision::Timed { .. } => "found",
                Decision::Cheapest { result, .. } => match result {
                    Cheapest::Count { .. } => "report",
                    Cheapest::Walks { .. } => "found",
                    Cheapest::NoPath => "no_path",
                    Cheapest::Exhausted => "exhausted",
                },
                Decision::Shortcut { .. }
                | Decision::Turns { .. }
                | Decision::Classes { .. }
                | Decision::Detours { .. } => match preview.quality() {
                    crate::playback::RouteQuality::Found => "found",
                    crate::playback::RouteQuality::NoPath => "no_path",
                    _ => "refused",
                },
                Decision::Route { .. }
                | Decision::Backups { .. }
                | Decision::Ranked { .. }
                | Decision::Repair { .. }
                | Decision::Visits { .. }
                | Decision::Field { .. }
                | Decision::Split { .. } => "found",
                Decision::Exhausted => "exhausted",
                Decision::Fares { .. } | Decision::DoorPairs { .. } => "report",
                Decision::NoPath | Decision::NoPair => "no_path",
                Decision::Replan { .. } => "replan",
                Decision::Refused { .. } => "refused",
            };
            AgentProfile {
                iid: iid.into(),
                status: status.into(),
                steps: outcome.route().map(|r| steps_from_route(r.len())),
                visits: match preview.decision {
                    Decision::Cheapest { visits, .. } => Some(visits),
                    _ => None,
                },
                cost: None,
                error: None,
            }
        }
        AgentOutcome::Found {
            route,
            cost,
            visits,
        } => AgentProfile {
            iid: iid.into(),
            status: "found".into(),
            steps: Some(steps_from_route(route.len())),
            cost: Some(cost_to_f64(*cost)),
            visits: *visits,
            error: None,
        },
        AgentOutcome::Partial {
            route,
            cost,
            visits,
            reason,
        } => AgentProfile {
            iid: iid.into(),
            status: "partial".into(),
            steps: Some(steps_from_route(route.len())),
            cost: Some(cost_to_f64(*cost)),
            visits: Some(*visits),
            error: Some(reason.clone()),
        },
        AgentOutcome::Fallback {
            route,
            cost,
            visits,
            reason,
        } => AgentProfile {
            iid: iid.into(),
            status: "fallback".into(),
            steps: Some(steps_from_route(route.len())),
            cost: Some(cost_to_f64(*cost)),
            visits: Some(*visits),
            error: Some(reason.clone()),
        },
        AgentOutcome::NoPath { visits } => AgentProfile {
            iid: iid.into(),
            status: "no_path".into(),
            steps: None,
            cost: None,
            visits: *visits,
            error: None,
        },
        AgentOutcome::Error { stage, message } => AgentProfile {
            iid: iid.into(),
            status: "error".into(),
            steps: None,
            cost: None,
            visits: None,
            error: Some(format!("{stage}: {message}")),
        },
    }
}

fn steps_from_route(waypoint_count: usize) -> usize {
    waypoint_count.saturating_sub(1)
}

fn cost_to_f64(cost: PathCostValue) -> f64 {
    match cost {
        PathCostValue::Int(v) => v as f64,
        PathCostValue::Float(v) => v,
    }
}

fn batch_outcome_slug(outcome: BatchRunOutcome) -> String {
    match outcome {
        BatchRunOutcome::AllFound => "all_found".into(),
        BatchRunOutcome::Mixed => "mixed".into(),
        BatchRunOutcome::AllFailed => "all_failed".into(),
    }
}

fn first_error_reason(report: &RunReport) -> Option<String> {
    report.agents.values().find_map(|outcome| match outcome {
        AgentOutcome::Preview { preview, .. }
            if preview.quality() != crate::playback::RouteQuality::Found =>
        {
            Some(preview.summary())
        }
        AgentOutcome::Error { stage, message } => Some(format!("{stage}: {message}")),
        AgentOutcome::Partial { reason, .. } | AgentOutcome::Fallback { reason, .. } => {
            Some(reason.clone())
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::RoutePoint;
    use crate::solver::{CaseSelection, SolverId};
    use std::collections::BTreeMap;

    #[test]
    fn steps_are_segments_not_waypoints() {
        let mut agents = BTreeMap::new();
        agents.insert(
            "a".into(),
            AgentOutcome::Found {
                route: vec![
                    RoutePoint::grid(0, 0, 0),
                    RoutePoint::grid(1, 1, 0),
                    RoutePoint::grid(2, 2, 0),
                ],
                cost: PathCostValue::Int(2),
                visits: Some(4),
            },
        );
        let report = RunReport {
            solver: SolverId("grid-astar"),
            shared_preview: None,
            outcome: BatchRunOutcome::AllFound,
            agents,
            solve_ms: 1.0,
            preparation_ms: None,
            replanning_ms: None,
            native_notes: vec![],
            budget_disclosure: None,
            mapf_makespan: None,
            mapf_sum_of_costs: None,
            mapf_failed: false,
            mapf_failure_reason: None,
            stationary_starts: BTreeMap::new(),
            input_revision: 0,
            assignment_revision: 0,
            surface_key: None,
            case_selection: CaseSelection::default(),
            pack_id: None,
            harness_kind: None,
            level_identifier: Some("L".into()),
        };
        let profile = profile_from_report(&report, "L", "iid", 0);
        assert_eq!(profile.agents[0].steps, Some(2));
        assert_eq!(profile.agents[0].cost, Some(2.0));
        assert_eq!(profile.outcome, "all_found");
    }
}
