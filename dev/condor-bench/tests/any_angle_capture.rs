//! Any-angle **capture** lane: hand-authored, generated, and promotion corpora.
//!
//! Bench-owned evidence for Theta*/Lazy Theta*/Anya and promotion pack wiring.
//! Resolves capture selection and report paths toward `target/condor/`; exact
//! oracle differentials remain in harness `any_angle_oracles`.

use condor_core::Point2;
use condor_grid::{AnyAnglePathfinder, AnyAngleSearchRequest, Grid, ThetaStar};

#[path = "any_angle_capture/anya.rs"]
mod anya;
#[path = "any_angle_capture/generated_benchmark.rs"]
mod generated_benchmark;
#[path = "any_angle_capture/hand_authored.rs"]
mod hand_authored;
#[path = "any_angle_capture/lazy_theta.rs"]
mod lazy_theta;
#[path = "any_angle_capture/promotion_corpus.rs"]
mod promotion_corpus;

#[test]
fn mature_any_angle_solver_returns_a_direct_cost() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let result = ThetaStar
        .search(
            &grid,
            AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        )
        .expect("open vertices are valid");

    assert!(result.is_found());
    assert!((result.path().expect("result is found").cost() - 18.0_f64.sqrt()).abs() < 1e-9);
}
