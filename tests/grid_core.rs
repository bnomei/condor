// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "correctness_fixture_pack_v0.rs"]
mod correctness_fixture_pack_v0;
#[path = "flow_field_foundation_v0.rs"]
mod flow_field_foundation_v0;
#[path = "grid_construction_v0.rs"]
mod grid_construction_v0;
#[path = "grid_reachability_v0.rs"]
mod grid_reachability_v0;
#[path = "jps_plus_v0.rs"]
mod jps_plus_v0;
#[path = "subgoal_graph_foundation_v0.rs"]
mod subgoal_graph_foundation_v0;
#[path = "uniform_benchmark_correctness_fixture_pack_v0.rs"]
mod uniform_benchmark_correctness_fixture_pack_v0;
#[path = "weighted_benchmark_scenario_pack_v0.rs"]
mod weighted_benchmark_scenario_pack_v0;
#[path = "weighted_correctness_fixture_pack_v0.rs"]
mod weighted_correctness_fixture_pack_v0;
#[path = "weighted_cost_fixture_pack_v0.rs"]
mod weighted_cost_fixture_pack_v0;
