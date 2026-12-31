//! Read-only browser for the developer catalogs in `condor_bench`.
//!
//! The TUI and `--summary` use the same [`CondorLabModel`] snapshot of solver
//! picks, consumer surfaces, benchmark coverage and progress, stability, and
//! the community atlas. Evidence IDs and capture commands are labels: Lab
//! neither reads nor writes generated evidence and never runs the commands.

mod app;
mod model;
mod summary;
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
