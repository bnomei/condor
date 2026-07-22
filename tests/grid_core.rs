// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "correctness_fixture_pack_v0.rs"]
mod correctness_fixture_pack_v0;
#[path = "weighted_cost_fixture_pack_v0.rs"]
mod weighted_cost_fixture_pack_v0;
