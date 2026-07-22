//! Navmesh solver implementations.

pub mod channel_search;
pub mod ta_star;
pub mod tra_star;

// Candidate code is deliberately private: it shares the normal navmesh crate
// and validation route, but is not yet part of the supported solver surface.
#[allow(dead_code)]
mod tra_star_portal_corner_graph;
