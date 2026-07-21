//! Read-only **condor-lab** terminal UI over Condor's public catalog surfaces.
//!
//! Productization browser for solver portfolio picks, consumer surfaces,
//! benchmark scorecard/progress, stability matrix, and community atlas rows.

mod app;
mod model;
mod summary;
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
