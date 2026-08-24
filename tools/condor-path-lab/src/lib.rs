//! Mutable LDtk Path Lab for Condor's public planar solvers.
//!
//! Loads one LDtk 1.5.3 project, resolves its implicit root levels or sole
//! explicit world, edits supported authored values in place, runs every runnable
//! public planar solver, and plays returned routes on a heat-tinted canvas.
//!
//! Does not run benchmarks, write Condor sidecars, expose private candidates, or
//! synthesize internal search-expansion frames.

/// Application workspace state, mode machine, and session glue.
pub mod app;
/// Colon-command parsing (`:w`, `:set`, `:reroll-goals`, …).
pub mod command;
/// Level contract / meta types stamped into committed corpus LDtk levels.
pub mod corpus;
/// LDtk 1.5.3 document load, validation, mutation, and Agent→Goal assignment.
pub mod document;
/// Route timeline playback for solved agent paths.
pub mod playback;
/// Project LDtk levels into grid / polygon / navmesh solver inputs.
pub mod projection;
/// Headless `--run` mode: level/agent selectors and compact JSON profiles.
pub mod run;
/// Public planar solver registry, batch runs, and compatibility gates.
pub mod solver;
/// Ratatui terminal UI: input routing, frame render, terminal lifecycle.
pub mod tui;

pub use app::{App, Mode, WorkspaceState};
pub use document::{
    AssignmentConfig, AssignmentState, DocumentError, ResolvedGoal, SourceRevision, SurfaceKey,
    WorldScope, WorldSession, resolve_project_path,
};
pub use playback::{PlaybackState, RoutePoint, RouteTimeline, TurnClock};
pub use run::{RunArgs, RunDocument, RunResult, RunSummary, execute_run, run_and_print};
pub use solver::{
    AgentOutcome, BatchRunOutcome, CaseSelection, CostUnit, LifecycleState, PathCostValue,
    RunReport, SelectionIntent, SolverDescriptor, SolverId, SolverRegistry, SolverSession,
    all_descriptors, default_case_selection, ensure_legal_case_selection,
};
pub use tui::state::{BrowserNodeId, Overlay, PathFocus, PickerKind};
pub use tui::{handle_key, render, run_tui};
