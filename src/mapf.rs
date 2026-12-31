//! Plan and check simultaneous grid routes for multiple agents (MAPF).
//!
//! [`MapfStarterPlanner`] reserves routes in agent order. Failure in that
//! order does not rule out a plan. Use [`MapfProblem::validate_plan`] to
//! detect conflicts such as sharing a cell or swapping cells in one tick.

pub use condor_grid::mapf::*;
