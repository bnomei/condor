//! Prepared-grid capture tests compare temporary JSON reports with A* results.
//!
//! The HPA* atlas report uses separate synthetic Criterion estimates for
//! preprocessing and search. The story reports time repeated queries directly.

#[path = "grid_preprocessing_capture/hierarchical.rs"]
mod hierarchical;
#[path = "grid_preprocessing_capture/multi_query.rs"]
mod multi_query;
