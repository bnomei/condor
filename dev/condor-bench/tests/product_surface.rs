// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "consumer_surface_index_v0.rs"]
mod consumer_surface_index_v0;
#[path = "public_api_curation_v0.rs"]
mod public_api_curation_v0;
#[path = "public_evidence_artifact_freshness_v0.rs"]
mod public_evidence_artifact_freshness_v0;
#[path = "public_surface_audit_v0.rs"]
mod public_surface_audit_v0;
#[path = "stability_matrix_v0.rs"]
mod stability_matrix_v0;
