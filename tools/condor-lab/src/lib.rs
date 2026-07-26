//! Read-only **lab** TUI over Condor's public catalog surfaces.
//!
//! Productization browser for solver portfolio picks, consumer surfaces, benchmark
//! scorecard/progress, stability matrix, and community atlas rows. Materializes a frozen
//! [`CondorLabModel`] from `condor_bench` static catalogs (plus one fallible community-atlas
//! join) and either drives the full-screen TUI or emits a deterministic `--summary` dump.
//!
//! Does not run benchmarks, write evidence, or mutate catalog sources. Keep new sections in
//! the model module and navigation pure in the app module; terminal ownership stays in the TUI.

/// Navigation state and section focus for the lab browser.
mod app;
/// Frozen catalog model rows, details, and section taxonomy.
mod model;
/// Deterministic `--summary` text dump of the model.
mod summary;
/// Full-screen TUI input, render, and terminal lifecycle.
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
