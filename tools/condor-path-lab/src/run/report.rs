//! Compact JSON profile projection for headless `--run`.

use serde::Serialize;

use crate::solver::{AgentOutcome, BatchRunOutcome, PathCostValue, RunReport};

/// Schema id stamped into every headless run document.
pub const PROFILE_SCHEMA: &str = "condor-path-lab-run/v1";

/// Root document written to stdout.
#[derive(Debug, Clone, Serialize)]
pub struct RunDocument {
    pub schema: &'static str,
    pub project: String,
    pub solver: String,
    pub levels: Vec<LevelProfile>,
    pub summary: RunSummary,
}

/// One level's profile row.
#[derive(Debug, Clone, Serialize)]
pub struct LevelProfile {
    pub level: String,
    pub iid: String,
    pub index: usize,
    pub outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub solve_ms: f64,
    pub agents: Vec<AgentProfile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapf_makespan: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapf_sum_of_costs: Option<u64>,
}

/// Per-agent compact stats (no routes).
#[derive(Debug, Clone, Serialize)]
pub struct AgentProfile {
    /// Full LDtk entity iid.
    pub iid: String,
    pub status: String,
    /// Polyline waypoint count minus one when a route exists; otherwise null.
    pub steps: Option<usize>,
    /// Solver cost when known.
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visits: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Aggregate counters across selected levels.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RunSummary {
    pub levels: usize,
    pub all_found: usize,
    pub mixed: usize,
    pub all_failed: usize,
    pub skipped: usize,
    pub incompatible: usize,
    pub agents_found: usize,
    pub agents_failed: usize,
    pub agents_other: usize,
}

impl RunSummary {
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
                "no_path" | "error" => self.agents_failed += 1,
                _ => self.agents_other += 1,
            }
        }
    }

    /// True when every non-skipped level fully solved.
    pub fn all_selected_solved(&self) -> bool {
        self.levels > 0
            && self.mixed == 0
            && self.all_failed == 0
            && self.incompatible == 0
            && self.all_found + self.skipped == self.levels
    }
}

/// Project a successful solver report into a level profile row.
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

    LevelProfile {
        level: level_identifier.to_string(),
        iid: level_iid.to_string(),
        index,
        outcome: batch_outcome_slug(report.outcome),
        reason: first_error_reason(report),
        solve_ms: report.solve_ms,
        agents,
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
        solve_ms: 0.0,
        agents: Vec::new(),
        mapf_makespan: None,
        mapf_sum_of_costs: None,
    }
}

/// Level row when the solver is incompatible with the surface.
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
        solve_ms: 0.0,
        agents: Vec::new(),
        mapf_makespan: None,
        mapf_sum_of_costs: None,
    }
}

fn agent_profile(iid: &str, outcome: &AgentOutcome) -> AgentProfile {
    match outcome {
        AgentOutcome::Found {
            route,
            cost,
            visits,
        } => AgentProfile {
            iid: iid.into(),
            status: "found".into(),
            steps: Some(steps_from_route(route.len())),
            cost: Some(cost_to_f64(*cost)),
            visits: Some(*visits),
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
            visits: Some(*visits),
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
                visits: 4,
            },
        );
        let report = RunReport {
            solver: SolverId("grid-astar"),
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
