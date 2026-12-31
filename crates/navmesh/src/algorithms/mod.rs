//! Corridor-based routing on a static navmesh.
//!
//! [`channel_search`] and [`ta_star`] build a corridor per query. [`tra_star`]
//! reuses prepared adjacency and optionally caches portal midpoints, not whole
//! routes. All three minimize portal hops during corridor selection and report
//! the Euclidean length of the resulting polyline.

pub mod channel_search;
pub mod ta_star;
pub mod tra_star;

#[allow(dead_code)]
mod tra_star_portal_corner_graph;
#[allow(dead_code)]
mod tra_star_portal_interval_search;
