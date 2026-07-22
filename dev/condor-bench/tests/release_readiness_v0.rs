use condor_bench::release_readiness::{ReleaseGateStatus, ReleaseReadiness};

#[test]
fn release_readiness_snapshot_has_all_gates() {
    let gates = ReleaseReadiness::gates();
    assert_eq!(gates.len(), 6, "expected six release-readiness gates");

    assert_eq!(gates[0].gate, "Public surface audit");
    assert_eq!(gates[0].status, ReleaseGateStatus::Complete);
    assert_eq!(gates[0].doc_path, "docs/public-surface-audit-v0.md");

    assert_eq!(gates[1].gate, "Public API curation");
    assert_eq!(
        gates[1].validation,
        "just test-condor-bench-product-surface"
    );

    assert_eq!(gates[2].gate, "Quickstart suite");
    assert_eq!(gates[2].validation, "cargo run --example quickstart_suite");

    assert_eq!(gates[3].gate, "Benchmark scorecard");
    assert_eq!(
        gates[3].artifact_path,
        Some("target/condor/catalogs/benchmark-scorecard-v0.json")
    );

    assert_eq!(gates[4].gate, "Stability matrix");
    assert_eq!(
        gates[4].artifact_path,
        Some("target/condor/catalogs/stability-matrix-v0.json")
    );

    let manual_gate = &gates[5];
    assert_eq!(manual_gate.gate, "Release readiness checklist");
    assert_eq!(manual_gate.status, ReleaseGateStatus::ManualChecklist);
    assert_eq!(
        manual_gate.artifact_path,
        Some("target/condor/catalogs/release-readiness-v0.json")
    );
}
