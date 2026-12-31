//! Prepared visibility graph timings for admitted v2 any-angle scenarios.
//!
//! `preprocess` builds and drops a graph per iteration. `repeated-query` runs
//! one search and `batch-32` runs the same request 32 times on a shared graph.
//! Both read cost and visit count; the batch retains only the last pair.
//! Corpus loading, admission and batch construction are outside the timings.

use std::hint::black_box;

use condor::{
    AnyAngleSearchRequest, PreparedAnyAngleBenchmarkAdmission, PreparedAnyAngleGrid,
    PreparedAnyAngleGridBuilder,
};
use condor_harness::any_angle::{AnyAngleBenchmarkScenario, load_any_angle_baseline_corpus_v2};
use criterion::{Criterion, criterion_group, criterion_main};

const BATCH_QUERY_COUNT: usize = 32;

fn prepared_any_angle_promotion(c: &mut Criterion) {
    let pack = load_any_angle_baseline_corpus_v2().expect("any-angle v2 corpus");
    let mut deferred_heavy = Vec::new();
    let mut unsupported = Vec::new();
    let builder = PreparedAnyAngleGridBuilder::new();

    for scenario in &pack.scenarios {
        match builder.default_benchmark_admission(&scenario.grid) {
            PreparedAnyAngleBenchmarkAdmission::Measure { .. } => {
                let prepared = builder
                    .preprocess(&scenario.grid)
                    .expect("default-measurable scenario should preprocess");
                benchmark_preprocess(c, scenario);
                benchmark_repeated_query(c, scenario, &prepared);
                benchmark_batch_queries(c, scenario, &prepared);
            }
            PreparedAnyAngleBenchmarkAdmission::DeferredHeavy { node_count } => {
                deferred_heavy.push((scenario.benchmark_path.clone(), node_count));
            }
            PreparedAnyAngleBenchmarkAdmission::Unsupported { error } => {
                unsupported.push((scenario.benchmark_path.clone(), error));
            }
        }
    }

    if !deferred_heavy.is_empty() {
        eprintln!("prepared-any-angle v2 deferred-heavy report:");
        for (scenario_id, node_count) in deferred_heavy {
            eprintln!("  deferred-heavy {scenario_id}: {node_count} retained nodes");
        }
    }
    if !unsupported.is_empty() {
        eprintln!("prepared-any-angle v2 admission report:");
        for (scenario_id, error) in unsupported {
            eprintln!("  unsupported {scenario_id}: {error}");
        }
    }
}

fn benchmark_preprocess(c: &mut Criterion, scenario: &AnyAngleBenchmarkScenario) {
    c.bench_function(
        &format!(
            "prepared-any-angle-grid-preprocess/{}",
            scenario.benchmark_path
        ),
        |bencher| {
            bencher.iter(|| {
                black_box(
                    PreparedAnyAngleGridBuilder::new()
                        .preprocess(black_box(&scenario.grid))
                        .expect("admitted scenario should preprocess"),
                );
            });
        },
    );
}

fn benchmark_repeated_query(
    c: &mut Criterion,
    scenario: &AnyAngleBenchmarkScenario,
    prepared: &PreparedAnyAngleGrid,
) {
    let request = admitted_request(scenario);
    c.bench_function(
        &format!(
            "prepared-any-angle-grid-repeated-query/{}",
            scenario.benchmark_path
        ),
        |bencher| {
            bencher.iter(|| {
                let result = prepared
                    .search(black_box(request))
                    .expect("admitted request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        },
    );
}

fn benchmark_batch_queries(
    c: &mut Criterion,
    scenario: &AnyAngleBenchmarkScenario,
    prepared: &PreparedAnyAngleGrid,
) {
    let batch = batch_requests(scenario);
    c.bench_function(
        &format!(
            "prepared-any-angle-grid-batch-{BATCH_QUERY_COUNT}/{}",
            scenario.benchmark_path
        ),
        |bencher| {
            bencher.iter(|| {
                let mut last = None;
                for request in &batch {
                    let result = prepared.search(black_box(*request)).expect("valid request");
                    last = Some((result.cost(), result.stats().visited_nodes));
                }
                black_box(last);
            });
        },
    );
}

fn admitted_request(scenario: &AnyAngleBenchmarkScenario) -> AnyAngleSearchRequest {
    scenario.request
}

fn batch_requests(scenario: &AnyAngleBenchmarkScenario) -> Vec<AnyAngleSearchRequest> {
    let seed = admitted_request(scenario);
    vec![seed; BATCH_QUERY_COUNT]
}

criterion_group!(benches, prepared_any_angle_promotion);
criterion_main!(benches);
