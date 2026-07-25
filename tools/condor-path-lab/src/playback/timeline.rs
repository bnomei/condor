//! Seekable multi-agent route timeline.

use std::collections::BTreeMap;

use super::{RoutePoint, RouteQuality};
use crate::solver::{AgentOutcome, RunReport};

#[derive(Debug, Clone)]
pub struct AgentRoute {
    pub agent_iid: String,
    pub points: Vec<RoutePoint>,
    pub quality: RouteQuality,
    pub hold_at_goal: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RouteTimeline {
    pub agents: Vec<AgentRoute>,
    pub final_turn: usize,
    pub mapf_failed: bool,
    pub mapf_failure_reason: Option<String>,
}

impl RouteTimeline {
    pub fn from_report(report: &RunReport) -> Self {
        let mut agents = Vec::new();
        let mut final_turn = 0usize;
        for (agent_iid, outcome) in &report.agents {
            let (points, quality, hold_at_goal) = match outcome {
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
        Self {
            agents,
            final_turn,
            mapf_failed: report.mapf_failed,
            mapf_failure_reason: report.mapf_failure_reason.clone(),
        }
    }

    /// Position of an agent at `turn`, holding at final endpoint when shorter.
    pub fn position_at(&self, agent_iid: &str, turn: usize) -> Option<RoutePoint> {
        let agent = self.agents.iter().find(|a| a.agent_iid == agent_iid)?;
        if agent.points.is_empty() {
            return None;
        }
        if let Some(point) = agent.points.iter().find(|p| p.turn() == turn) {
            return Some(*point);
        }
        // Hold at last available point when turn exceeds route length.
        agent.points.last().copied()
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnClock {
    Paused,
    Playing,
}

#[derive(Debug, Clone)]
pub struct PlaybackState {
    pub timeline: Option<RouteTimeline>,
    pub turn: usize,
    pub clock: TurnClock,
    pub speed: f32,
    pub timeline_focused: bool,
    pub accum_ms: f64,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            timeline: None,
            turn: 0,
            clock: TurnClock::Paused,
            speed: 1.0,
            timeline_focused: false,
            accum_ms: 0.0,
        }
    }
}

impl PlaybackState {
    pub fn load(&mut self, timeline: RouteTimeline) {
        self.timeline = Some(timeline);
        self.turn = 0;
        self.clock = TurnClock::Paused;
        self.accum_ms = 0.0;
    }

    pub fn clear(&mut self) {
        self.timeline = None;
        self.turn = 0;
        self.clock = TurnClock::Paused;
        self.accum_ms = 0.0;
    }

    pub fn final_turn(&self) -> usize {
        self.timeline.as_ref().map(|t| t.final_turn).unwrap_or(0)
    }

    pub fn toggle_play(&mut self) {
        self.clock = match self.clock {
            TurnClock::Paused => TurnClock::Playing,
            TurnClock::Playing => TurnClock::Paused,
        };
    }

    pub fn step_forward(&mut self) {
        let final_turn = self.final_turn();
        self.turn = (self.turn + 1).min(final_turn);
    }

    pub fn step_back(&mut self) {
        self.turn = self.turn.saturating_sub(1);
    }

    pub fn jump_first(&mut self) {
        self.turn = 0;
    }

    pub fn jump_final(&mut self) {
        self.turn = self.final_turn();
    }

    pub fn seek(&mut self, turn: usize) {
        self.turn = turn.min(self.final_turn());
    }

    pub fn seek_relative(&mut self, delta: isize) {
        let turn = if delta.is_negative() {
            self.turn.saturating_sub(delta.unsigned_abs())
        } else {
            self.turn.saturating_add(delta as usize)
        };
        self.seek(turn);
    }

    pub fn slower(&mut self) {
        self.speed = (self.speed / 2.0).max(0.125);
    }

    pub fn faster(&mut self) {
        self.speed = (self.speed * 2.0).min(16.0);
    }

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
