//! Read-only **condor-lab** terminal UI over Condor's public catalog surfaces.
//!
//! Productization browser for solver portfolio picks, consumer surfaces,
//! benchmark scorecard/progress, stability matrix, and community atlas rows.
//! Library entrypoint used by the `condor-lab` binary (`src/bin/condor-lab.rs`).
//!
//! # Sections (via [`CondorLabModel::from_catalogs`])
//!
//! | Section id | Source API |
//! |------------|------------|
//! | `solver-picks` | [`crate::SolverPortfolio::catalog`] |
//! | `consumer-surfaces` | [`crate::consumer_surface_index::ConsumerSurfaceIndex::catalog`] |
//! | `benchmark-coverage` | [`crate::benchmark_scorecard::BenchmarkScorecard::rows`] |
//! | `benchmark-progress` | [`crate::benchmark_progress_tracker::BenchmarkProgressTracker::rows`] |
//! | `stability` | [`crate::stability_matrix::StabilityMatrix::rows`] |
//! | `atlas-families` | [`crate::community_benchmark_atlas::CommunityBenchmarkAtlas::families`] |
//! | `atlas-scenarios` | [`crate::community_benchmark_atlas::CommunityBenchmarkAtlas::scenario_index`] |
//!
//! # Process boundary
//!
//! No benchmarks, artifact writes, network I/O, or exported JSON parsing.
//! Summary mode prints to stdout; TUI mode owns the terminal (raw mode +
//! alternate screen) until exit.

mod app;
mod model;
mod summary;
mod tui;

pub use app::CondorLabApp;
pub use model::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};
pub use summary::render_summary;
pub use tui::{handle_tui_key, render_tui, run_tui};
