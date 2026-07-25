//! Cross-domain **endpoint contracts** for invalid starts, goals, and updates.
//!
//! Shared rejection and error-shape checks across grid search, replanners,
//! interpolated replan, and continuous/polygonal request surfaces so each lane
//! agrees on out-of-bounds and blocked-endpoint boundaries.

#[path = "cross_domain/endpoint_contracts.rs"]
mod endpoint_contracts;
