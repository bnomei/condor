//! Replan after changes to tile costs or walkability.
//!
//! Initialize a [`GridReplanner`] such as [`crate::DStarLite`] for one trip,
//! send edits to the planner, then call [`GridReplanner::replan`]. For
//! fractional endpoints, [`crate::FieldDStar`] implements
//! [`InterpolatedGridReplanner`]. Check the [`InterpolatedPathOutcome`]
//! before treating a partial path as a route to the goal.

pub use condor_grid::replanning::*;
