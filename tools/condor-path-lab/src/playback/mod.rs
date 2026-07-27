//! Returned-route playback timeline and controls.
//!
//! Converts solver [`crate::solver::RunReport`] outcomes into seekable
//! multi-agent timelines for the Run-mode canvas. Does not re-run solvers or
//! invent expansion frames—only materializes returned waypoints and quality tags.

mod route;
mod timeline;

pub use route::{RoutePoint, RouteQuality};
pub use timeline::{AgentRoute, PlaybackState, RouteTimeline, TurnClock};
