//! Seekable playback of solver and preview routes on the Path Lab canvas.
//! Turns follow samples from a [`crate::solver::RunReport`], not search expansions.

mod route;
mod timeline;

pub use route::{RoutePoint, RouteQuality};
pub use timeline::{AgentRoute, PlaybackState, RouteTimeline, TurnClock};
