//! Path Lab runs Condor's planar solvers and previews on LDtk 1.5.3 projects.
//!
//! The TUI edits one active level and plays back returned routes. The headless
//! runner profiles selected levels without saving changes. Both read root
//! levels or a single explicit world through [`WorldSession`].

pub mod app;
pub mod command;
pub mod corpus;
pub mod document;
pub mod playback;
pub mod projection;
pub mod run;
pub mod solver;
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
