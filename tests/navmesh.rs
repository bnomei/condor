// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "channel_search_v0.rs"]
mod channel_search_v0;
#[path = "dynamic_navmesh_rebuild_query_v0.rs"]
mod dynamic_navmesh_rebuild_query_v0;
#[path = "dynamic_navmesh_update_foundation_v0.rs"]
mod dynamic_navmesh_update_foundation_v0;
#[path = "navmesh_exact_discriminator_v1.rs"]
mod navmesh_exact_discriminator_v1;
#[path = "navmesh_exact_mesh_adapter_v0.rs"]
mod navmesh_exact_mesh_adapter_v0;
#[path = "navmesh_exact_search_contract_v0.rs"]
mod navmesh_exact_search_contract_v0;
#[path = "navmesh_foundation_v0.rs"]
mod navmesh_foundation_v0;
#[path = "polyanya_v0.rs"]
mod polyanya_v0;
#[path = "practical_navmesh_v0.rs"]
mod practical_navmesh_v0;
#[path = "prepared_navmesh_foundation_v0.rs"]
mod prepared_navmesh_foundation_v0;
#[path = "ta_star_v0.rs"]
mod ta_star_v0;
#[path = "tra_star_portal_transition_cache_v0.rs"]
mod tra_star_portal_transition_cache_v0;
#[path = "tra_star_v0.rs"]
mod tra_star_v0;
#[path = "tra_star_waypoint_database_adaptive_lru_v0.rs"]
mod tra_star_waypoint_database_adaptive_lru_v0;
#[path = "tra_star_waypoint_database_cost_aware_eviction_v0.rs"]
mod tra_star_waypoint_database_cost_aware_eviction_v0;
#[path = "tra_star_waypoint_database_fixed_admission_threshold_v0.rs"]
mod tra_star_waypoint_database_fixed_admission_threshold_v0;
#[path = "tra_star_waypoint_database_fixed_demotion_rule_v0.rs"]
mod tra_star_waypoint_database_fixed_demotion_rule_v0;
#[path = "tra_star_waypoint_database_fixed_promotion_rule_v0.rs"]
mod tra_star_waypoint_database_fixed_promotion_rule_v0;
#[path = "tra_star_waypoint_database_lazy_query_v0.rs"]
mod tra_star_waypoint_database_lazy_query_v0;
#[path = "tra_star_waypoint_database_policy_profile_v1.rs"]
mod tra_star_waypoint_database_policy_profile_v1;
#[path = "tra_star_waypoint_database_static_v0.rs"]
mod tra_star_waypoint_database_static_v0;
#[path = "tra_star_waypoint_database_two_tier_lru_v0.rs"]
mod tra_star_waypoint_database_two_tier_lru_v0;
