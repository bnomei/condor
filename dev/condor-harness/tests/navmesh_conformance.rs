//! Starter fixtures check navmesh connectivity, prepared queries and Polyanya paths.
//! Update traces compare raw and rebuilt snapshots after cell and portal toggles.

#[path = "navmesh_conformance/dynamic_rebuild.rs"]
mod dynamic_rebuild;
#[path = "navmesh_conformance/dynamic_updates.rs"]
mod dynamic_updates;
#[path = "navmesh_conformance/exact_search_contract.rs"]
mod exact_search_contract;
#[path = "navmesh_conformance/polyanya_exactness.rs"]
mod polyanya_exactness;
#[path = "navmesh_conformance/prepared_runtime.rs"]
mod prepared_runtime;
#[path = "navmesh_conformance/starter_fixtures.rs"]
mod starter_fixtures;
#[path = "navmesh_conformance/support/mod.rs"]
mod support;
