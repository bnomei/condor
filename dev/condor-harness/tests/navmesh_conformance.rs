//! Navmesh corpus correctness and dynamic-update conformance.

#[path = "navmesh_conformance/dynamic_rebuild.rs"]
mod dynamic_rebuild;
#[path = "navmesh_conformance/dynamic_updates.rs"]
mod dynamic_updates;
#[path = "navmesh_conformance/exactness.rs"]
mod exactness;
#[path = "navmesh_conformance/mesh_adapter.rs"]
mod mesh_adapter;
#[path = "navmesh_conformance/polyanya_exactness.rs"]
mod polyanya_exactness;
#[path = "navmesh_conformance/prepared_runtime.rs"]
mod prepared_runtime;
#[path = "navmesh_conformance/search_contract.rs"]
mod search_contract;
#[path = "navmesh_conformance/starter_fixtures.rs"]
mod starter_fixtures;
#[path = "navmesh_conformance/support/mod.rs"]
mod support;
