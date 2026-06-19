//! Read-only model, summary, and full-screen TUI for the `condor-lab` terminal lab.
//!
//! The lab browses solver picks, consumer surfaces, benchmark coverage,
//! benchmark progress, stability, and community atlas rows through the same
//! transient catalog model. It does not execute benchmarks or mutate artifacts.

mod app;
mod model;
mod summary;
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
