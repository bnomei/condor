//! Read-only model and summary foundation for the `condor-lab` terminal lab.
//!
//! The full-screen renderer is intentionally staged separately. This module
//! owns the catalog adapters and pure navigation state that renderer will use.

mod app;
mod model;
mod summary;
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
