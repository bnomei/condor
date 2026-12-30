//! Seekable multi-agent route timeline.
//!
//! [`RouteTimeline`] normalizes a batch solver report into per-Agent samples and
//! a shared turn scrubber; [`PlaybackState`] owns pause/play, speed, and wall-time
//! tick accumulation for the TUI.

use std::collections::BTreeMap;

use super::{RoutePoint, RouteQuality};
use crate::solver::{AgentOutcome, RunReport};

/// One Agent's returned path samples and playback quality for the canvas.
///
/// `hold_at_goal` is true only for full `Found` routes so scrubbing past the
/// last sample keeps the Agent parked on its Goal; partial/fallback routes do
/// not invent a hold.
#[derive(Debug, Clone)]
pub struct AgentRoute {
    /// Agent entity iid this route belongs to.
    pub agent_iid: String,
    /// Ordered samples for seekable playback.
    pub points: Vec<RoutePoint>,
    /// Found / partial / fallback / no-path quality for canvas styling.
    pub quality: RouteQuality,
    /// When true, scrubbing past the last sample parks the agent on the goal.
    pub hold_at_goal: bool,
}

/// Normalized multi-agent plan ready for seekable turn playback.
///
/// Built from a solver [`RunReport`]; `final_turn` is the max route turn or
/// MAPF makespan. MAPF failure flags surface without synthesizing routes.
#[derive(Debug, Clone, Default)]
pub struct RouteTimeline {
    /// Per-agent routes for the canvas.
    pub agents: Vec<AgentRoute>,
    /// Inclusive last turn index for the scrubber.
    pub final_turn: usize,
    /// True when the joint MAPF planner failed (no synthesized routes).
    pub mapf_failed: bool,
    /// Optional MAPF failure detail for the status line.
    pub mapf_failure_reason: Option<String>,
}

impl RouteTimeline {
    /// Maps each `AgentOutcome` into an [`AgentRoute`] and computes `final_turn`.
    ///
    /// Error outcomes may keep a single stationary start sample from the report
    /// so the Agent remains visible. Makespan extends `final_turn` when present.
    pub fn from_report(report: &RunReport) -> Self {
        let mut agents = Vec::new();
        let mut final_turn = 0usize;
        for (agent_iid, outcome) in &report.agents {
            let (points, quality, hold_at_goal) = match outcome {
                AgentOutcome::Preview { route, .. } => {
                    (route.clone(), outcome.quality(), !route.is_empty())
                }
                AgentOutcome::Found { route, .. } => (route.clone(), RouteQuality::Found, true),
                AgentOutcome::Partial { route, .. } => {
                    (route.clone(), RouteQuality::Partial, false)
                }
                AgentOutcome::Fallback { route, .. } => {
                    (route.clone(), RouteQuality::Fallback, false)
                }
                AgentOutcome::NoPath { .. } => (Vec::new(), RouteQuality::NoPath, false),
                AgentOutcome::Error { .. } => (
                    report
                        .stationary_starts
                        .get(agent_iid)
                        .copied()
                        .into_iter()
                        .collect(),
                    RouteQuality::Error,
                    false,
                ),
            };
            if let Some(last) = points.last() {
                final_turn = final_turn.max(last.turn());
            }
            agents.push(AgentRoute {
                agent_iid: agent_iid.clone(),
                points,
                quality,
                hold_at_goal,
            });
        }
        if let Some(makespan) = report.mapf_makespan {
            final_turn = final_turn.max(makespan);
        }
        // The shift continues after every first arrival. Do not pad the walks
        // or count parking ticks as steps in the runner.
        if let Some(crate::solver::preview::Decision::Departures(d)) =
            report.preview().map(|p| &p.decision)
            && agents.iter().any(|a| a.hold_at_goal)
        {
            final_turn = d.horizon;
        }
        Self {
            agents,
            final_turn,
            mapf_failed: report.mapf_failed,
            mapf_failure_reason: report.mapf_failure_reason.clone(),
        }
    }

    /// Position of an agent at `turn`, holding only complete routes at their goal.
    pub fn position_at(&self, agent_iid: &str, turn: usize) -> Option<RoutePoint> {
        let agent = self.agents.iter().find(|a| a.agent_iid == agent_iid)?;
        if agent.points.is_empty() {
            return None;
        }
        if let Some(point) = agent.points.iter().find(|p| p.turn() == turn) {
            return Some(*point);
        }
        let last = agent.points.last().copied()?;
        (agent.hold_at_goal && turn > last.turn()).then_some(last)
    }

    /// Snapshot of every Agent position at `turn`, keyed by Agent iid.
    ///
    /// Agents with empty routes are omitted. Complete routes hold at the goal;
    /// partial and fallback routes disappear after their final returned sample.
    pub fn positions_at(&self, turn: usize) -> BTreeMap<String, RoutePoint> {
        let mut out = BTreeMap::new();
        for agent in &self.agents {
            if let Some(point) = self.position_at(&agent.agent_iid, turn) {
                out.insert(agent.agent_iid.clone(), point);
            }
        }
        out
    }
}

/// Whether the playback turn clock is advancing on wall-time ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnClock {
    /// Wall-time ticks do not advance the scrubber.
    Paused,
    /// Wall-time ticks advance turns at the current speed.
    Playing,
}

/// Session playback controls: loaded timeline, current turn, and speed.
///
/// Speed multiplies the base 4 turns/second rate used by [`tick`](Self::tick).
/// Loading or clearing a timeline always pauses and resets the turn to 0.
#[derive(Debug, Clone)]
pub struct PlaybackState {
    /// Active multi-agent timeline, if a solve has been loaded.
    pub timeline: Option<RouteTimeline>,
    /// Current scrubber turn (0 ..= timeline.final_turn).
    pub turn: usize,
    /// Pause / play state for wall-time advancement.
    pub clock: TurnClock,
    /// Playback speed multiplier (1.0 = nominal 4 turns/second).
    pub speed: f32,
    /// Accumulated wall-time milliseconds toward the next turn step.
    pub accum_ms: f64,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            timeline: None,
            turn: 0,
            clock: TurnClock::Paused,
            speed: 1.0,
            accum_ms: 0.0,
        }
    }
}

impl PlaybackState {
    /// Installs a new timeline, pauses, and seeks turn 0 with a cleared tick accumulator.
    pub fn load(&mut self, timeline: RouteTimeline) {
        self.timeline = Some(timeline);
        self.turn = 0;
        self.clock = TurnClock::Paused;
        self.accum_ms = 0.0;
    }

    /// Drops the loaded timeline and resets clock state (does not touch speed).
    pub fn clear(&mut self) {
        self.timeline = None;
        self.turn = 0;
        self.clock = TurnClock::Paused;
        self.accum_ms = 0.0;
    }

    /// End turn of the loaded timeline, or 0 when none is loaded.
    pub fn final_turn(&self) -> usize {
        self.timeline.as_ref().map(|t| t.final_turn).unwrap_or(0)
    }

    /// Toggles between paused and playing without changing the current turn.
    pub fn toggle_play(&mut self) {
        self.clock = match self.clock {
            TurnClock::Paused => TurnClock::Playing,
            TurnClock::Playing => TurnClock::Paused,
        };
    }

    /// Advances one turn, clamped to [`final_turn`](Self::final_turn).
    pub fn step_forward(&mut self) {
        let final_turn = self.final_turn();
        self.turn = (self.turn + 1).min(final_turn);
    }

    /// Rewinds one turn (saturates at 0).
    pub fn step_back(&mut self) {
        self.turn = self.turn.saturating_sub(1);
    }

    /// Seeks to turn 0.
    pub fn jump_first(&mut self) {
        self.turn = 0;
    }

    /// Seeks to the timeline's final turn.
    pub fn jump_final(&mut self) {
        self.turn = self.final_turn();
    }

    /// Absolute seek, clamped to `[0, final_turn]`.
    pub fn seek(&mut self, turn: usize) {
        self.turn = turn.min(self.final_turn());
    }

    /// Relative seek by signed turn delta, then clamps like [`seek`](Self::seek).
    pub fn seek_relative(&mut self, delta: isize) {
        let turn = if delta.is_negative() {
            self.turn.saturating_sub(delta.unsigned_abs())
        } else {
            self.turn.saturating_add(delta as usize)
        };
        self.seek(turn);
    }

    /// Halves playback speed down to 0.125×.
    pub fn slower(&mut self) {
        self.speed = (self.speed / 2.0).max(0.125);
    }

    /// Doubles playback speed up to 16×.
    pub fn faster(&mut self) {
        self.speed = (self.speed * 2.0).min(16.0);
    }

    /// Seeks turn 0, pauses, and clears the wall-time accumulator (keeps timeline).
    pub fn reset(&mut self) {
        self.turn = 0;
        self.clock = TurnClock::Paused;
        self.accum_ms = 0.0;
    }

    /// Advances playback using elapsed wall milliseconds.
    pub fn tick(&mut self, dt_ms: f64) {
        if self.clock != TurnClock::Playing {
            return;
        }
        if self.timeline.is_none() {
            return;
        }
        // Base: 4 turns per second at 1.0×.
        let ms_per_turn = 250.0 / f64::from(self.speed);
        self.accum_ms += dt_ms;
        while self.accum_ms >= ms_per_turn {
            self.accum_ms -= ms_per_turn;
            if self.turn >= self.final_turn() {
                self.clock = TurnClock::Paused;
                break;
            }
            self.turn += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_found_routes_hold_after_their_last_sample() {
        let timeline = RouteTimeline {
            agents: vec![
                AgentRoute {
                    agent_iid: "found".into(),
                    points: vec![RoutePoint::grid(0, 1, 2)],
                    quality: RouteQuality::Found,
                    hold_at_goal: true,
                },
                AgentRoute {
                    agent_iid: "partial".into(),
                    points: vec![RoutePoint::grid(0, 3, 4)],
                    quality: RouteQuality::Partial,
                    hold_at_goal: false,
                },
            ],
            final_turn: 2,
            ..RouteTimeline::default()
        };
        assert_eq!(
            timeline.position_at("found", 2),
            Some(RoutePoint::grid(0, 1, 2))
        );
        assert_eq!(timeline.position_at("partial", 2), None);
    }
}
