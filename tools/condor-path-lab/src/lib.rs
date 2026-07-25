//! Mutable LDtk Path Lab for Condor's public planar solvers.
//!
//! Loads one LDtk 1.5.3 project, resolves its implicit root levels or sole
//! explicit world, edits supported authored values in place, runs every runnable
//! public planar solver, and plays returned routes on a heat-tinted canvas.
//!
//! Does not run benchmarks, write Condor sidecars, expose private candidates, or
//! synthesize internal search-expansion frames.

pub mod app;
pub mod command;
pub mod document;
pub mod playback;
pub mod projection;
pub mod solver;
pub mod tui;

pub use app::{App, Mode, WorkspaceState};
pub use document::{
    AssignmentConfig, AssignmentState, DocumentError, ResolvedGoal, SourceRevision, WorldScope,
    WorldSession, resolve_project_path,
};
pub use playback::{PlaybackState, RoutePoint, RouteTimeline, TurnClock};
pub use solver::{
    AgentOutcome, BatchRunOutcome, CostUnit, LifecycleState, PathCostValue, RunReport,
    SolverDescriptor, SolverId, SolverRegistry, SolverSession, all_descriptors,
};
pub use tui::{handle_key, render, run_tui};
