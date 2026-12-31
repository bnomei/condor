//! Report contracts for selected scenarios from the v2 any-angle promotion corpus.
//! Oracle rows omit timing. Prepared rows record admission even when no Criterion
//! estimates are available.

use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::{AnyAnglePathfinder, ThetaStar};
use condor_bench::{
    any_angle_report::{
        ANY_ANGLE_V2_REPORT_FORMAT_VERSION, ANY_ANGLE_V2_SCENARIO_METADATA_VERSION,
        topology_counters_for_grid, visited_nodes_label_for_algorithm,
    },
    benchmark_report_support, capture_benchmark_report,
};
use condor_harness::any_angle::{
    AnyAngleBenchmarkPack, AnyAngleBenchmarkScenario, load_any_angle_baseline_corpus_v2,
};

#[path = "../../examples/capture_prepared_any_angle_promotion_report.rs"]
#[allow(dead_code)]
mod capture_prepared_any_angle_promotion_report;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

const V2_MANIFEST_PATH: &str = "fixtures/any-angle/promotion-corpus.toml";

#[test]
fn capture_selection_supports_any_angle_baseline_v2() {
    let selection = capture_benchmark_report::capture_selection_from_args(&[
        "any-angle-v2".to_string(),
        "theta-star".to_string(),
    ])
    .expect("v2 selection");
    assert_eq!(
        selection.pack_kind,
        capture_benchmark_report::PackKind::AnyAngleBaselineV2
    );
    assert_eq!(
        selection.algorithm,
        capture_benchmark_report::AlgorithmKind::ThetaStar
    );
}

#[test]
fn baseline_corpus_v2_smoke_capture_report_matches_pack_results_for_all_solvers() {
    let criterion_root = fresh_temp_dir("any-angle-v2-capture-root");
    let output_root = fresh_temp_dir("any-angle-v2-capture-output");
    let pack = v2_smoke_pack(&load_any_angle_baseline_corpus_v2().expect("v2 corpus should load"));

    for algorithm in [
        capture_benchmark_report::AlgorithmKind::ThetaStar,
        capture_benchmark_report::AlgorithmKind::LazyThetaStar,
        capture_benchmark_report::AlgorithmKind::Anya,
    ] {
        let output_path = output_root.join(format!(
            "{}-any-angle-promotion-corpus-smoke.json",
            algorithm.name()
        ));

        for (index, scenario) in pack.scenarios.iter().enumerate() {
            write_estimates(
                &criterion_root,
                &scenario.benchmark_id(algorithm.name()),
                80_000.0 + (index as f64 * 11_000.0),
            );
        }

        capture_benchmark_report::capture_any_angle_report_for_pack(
            algorithm,
            pack.clone(),
            V2_MANIFEST_PATH,
            &criterion_root,
            &output_path,
        )
        .expect("v2 smoke capture should succeed");

        let report =
            benchmark_report_support::load_report(&output_path).expect("report should parse");
        assert_eq!(report.format_version, ANY_ANGLE_V2_REPORT_FORMAT_VERSION);
        assert_eq!(
            report.scenario_metadata_version,
            Some(ANY_ANGLE_V2_SCENARIO_METADATA_VERSION)
        );
        assert_eq!(report.pack_id, "any-angle-promotion-corpus");
        assert_eq!(report.manifest_path, V2_MANIFEST_PATH);
        assert_eq!(
            report.benchmark_command,
            "cargo bench --bench any_angle_promotion"
        );
        assert_eq!(report.scenarios.len(), pack.scenarios.len());

        for scenario in &report.scenarios {
            assert_eq!(scenario.movement_model, "any-angle-grid");
            assert!(!scenario.visited_nodes_label.is_empty());
            assert!(!scenario.solver_role.is_empty());
            assert!(scenario.timing_measured);
            assert!(scenario.timing_ns.is_some());
            let metadata = scenario
                .scenario_metadata
                .as_ref()
                .expect("v2 scenario metadata should be present");
            assert_eq!(metadata.scenario_id, scenario.scenario_id);
            assert_eq!(metadata.corpus_id, report.pack_id);
            assert!(
                scenario.width.unwrap_or(0) <= 64,
                "smoke capture should avoid large-scale scenarios: {}",
                scenario.scenario_id
            );
        }
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[test]
fn baseline_corpus_v2_smoke_portfolio_validation_matches_scenario_identity() {
    let criterion_root = fresh_temp_dir("any-angle-v2-portfolio-root");
    let output_root = fresh_temp_dir("any-angle-v2-portfolio-output");
    let pack = v2_smoke_portfolio_pack(
        &load_any_angle_baseline_corpus_v2().expect("v2 corpus should load"),
    );

    let theta_output = output_root.join("theta-star-any-angle-promotion-corpus-smoke.json");
    let lazy_output = output_root.join("lazy-theta-star-any-angle-promotion-corpus-smoke.json");
    let anya_output = output_root.join("anya-any-angle-promotion-corpus-smoke.json");

    for (index, scenario) in pack.scenarios.iter().enumerate() {
        let slope = 70_000.0 + (index as f64 * 9_000.0);
        write_estimates(&criterion_root, &scenario.benchmark_id("theta-star"), slope);
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("lazy-theta-star"),
            slope + 1_000.0,
        );
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("anya"),
            slope + 2_000.0,
        );
    }

    capture_benchmark_report::capture_any_angle_report_for_pack(
        capture_benchmark_report::AlgorithmKind::ThetaStar,
        pack.clone(),
        V2_MANIFEST_PATH,
        &criterion_root,
        &theta_output,
    )
    .expect("theta-star capture");
    capture_benchmark_report::capture_any_angle_report_for_pack(
        capture_benchmark_report::AlgorithmKind::LazyThetaStar,
        pack.clone(),
        V2_MANIFEST_PATH,
        &criterion_root,
        &lazy_output,
    )
    .expect("lazy-theta-star capture");
    capture_benchmark_report::capture_any_angle_report_for_pack(
        capture_benchmark_report::AlgorithmKind::Anya,
        pack,
        V2_MANIFEST_PATH,
        &criterion_root,
        &anya_output,
    )
    .expect("anya capture");

    let theta = benchmark_report_support::load_report(&theta_output).expect("theta report");
    let lazy = benchmark_report_support::load_report(&lazy_output).expect("lazy report");
    let anya = benchmark_report_support::load_report(&anya_output).expect("anya report");

    let expected_costs = theta
        .scenarios
        .iter()
        .map(|scenario| {
            let source = load_any_angle_baseline_corpus_v2()
                .expect("v2 corpus")
                .scenarios
                .into_iter()
                .find(|entry| entry.scenario_id == scenario.scenario_id)
                .expect("smoke scenario should exist in canonical pack");
            (
                scenario.scenario_id.clone(),
                ThetaStar
                    .search(&source.grid, source.request)
                    .expect("valid")
                    .path()
                    .map(|path| path.cost()),
            )
        })
        .collect::<BTreeMap<_, _>>();

    benchmark_report_support::validate_portfolio(&[theta.clone(), lazy, anya])
        .expect("v2 smoke portfolio should share scenario identity");

    for scenario in &theta.scenarios {
        match (
            scenario.path_cost,
            expected_costs.get(&scenario.scenario_id).copied().flatten(),
        ) {
            (None, None) => {}
            (Some(actual), Some(expected)) => {
                assert!(
                    (actual - expected).abs() <= 1e-9,
                    "path cost mismatch for {}",
                    scenario.scenario_id
                );
            }
            (actual, expected) => {
                panic!(
                    "path cost presence mismatch for {} ({actual:?} vs {expected:?})",
                    scenario.scenario_id
                );
            }
        }
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[test]
fn capture_selection_supports_visibility_graph_oracle_on_v2() {
    let selection = capture_benchmark_report::capture_selection_from_args(&[
        "any-angle-v2".to_string(),
        "visibility-graph-oracle".to_string(),
    ])
    .expect("oracle selection");
    assert_eq!(
        selection.pack_kind,
        capture_benchmark_report::PackKind::AnyAngleBaselineV2
    );
    assert_eq!(
        selection.algorithm,
        capture_benchmark_report::AlgorithmKind::VisibilityGraphOracle
    );
}

#[test]
fn visited_nodes_labels_are_solver_specific_in_v2_capture() {
    assert_ne!(
        visited_nodes_label_for_algorithm("theta-star"),
        visited_nodes_label_for_algorithm("anya")
    );
    assert_ne!(
        visited_nodes_label_for_algorithm("anya"),
        visited_nodes_label_for_algorithm("visibility-graph-oracle")
    );
    assert_eq!(
        visited_nodes_label_for_algorithm("theta-star"),
        visited_nodes_label_for_algorithm("lazy-theta-star")
    );
}

#[test]
fn oracle_v2_capture_omits_timing_and_records_oracle_role() {
    let output_root = fresh_temp_dir("any-angle-v2-oracle-output");
    let output_path = output_root.join("visibility-graph-oracle-v2-smoke.json");
    let pack = v2_smoke_pack(&load_any_angle_baseline_corpus_v2().expect("v2 corpus"));

    capture_benchmark_report::capture_any_angle_oracle_v2_report(
        pack,
        V2_MANIFEST_PATH,
        &output_path,
    )
    .expect("oracle capture");

    let report = benchmark_report_support::load_report(&output_path).expect("oracle report");
    assert_eq!(report.format_version, ANY_ANGLE_V2_REPORT_FORMAT_VERSION);
    assert_eq!(
        report.evidence_role.as_deref(),
        Some("correctness-authority")
    );
    assert_eq!(report.algorithm, "visibility-graph-oracle");

    for scenario in &report.scenarios {
        assert_eq!(scenario.solver_role, "oracle");
        assert!(!scenario.timing_measured);
        assert!(scenario.timing_ns.is_none());
        assert_eq!(
            scenario.visited_nodes_label,
            visited_nodes_label_for_algorithm("visibility-graph-oracle")
        );
    }

    cleanup_temp_dir(&output_root);
}

#[test]
fn representative_scenario_metadata_is_deterministic() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus");
    let scenario = pack
        .scenarios
        .iter()
        .find(|entry| entry.scenario_id == "aa-v2-density-1")
        .expect("density scenario");

    let output_root = fresh_temp_dir("any-angle-v2-metadata-output");
    let criterion_root = fresh_temp_dir("any-angle-v2-metadata-criterion");
    let output_path = output_root.join("theta-star-density-1.json");
    let smoke_pack = AnyAngleBenchmarkPack {
        pack_id: pack.pack_id.clone(),
        format_version: pack.format_version,
        scenarios: vec![scenario.clone()],
    };

    write_estimates(
        &criterion_root,
        &scenario.benchmark_id("theta-star"),
        90_000.0,
    );
    capture_benchmark_report::capture_any_angle_report_for_pack(
        capture_benchmark_report::AlgorithmKind::ThetaStar,
        smoke_pack,
        V2_MANIFEST_PATH,
        &criterion_root,
        &output_path,
    )
    .expect("capture");

    let report = benchmark_report_support::load_report(&output_path).expect("report");
    let metadata = report.scenarios[0]
        .scenario_metadata
        .as_ref()
        .expect("metadata");
    assert_eq!(metadata.generator_seed, Some(101));
    assert_eq!(metadata.topology_kind, "salt_and_pepper");
    assert_eq!(
        metadata.topology_counters,
        topology_counters_for_grid(&scenario.grid)
    );
    assert_eq!(metadata.blocked_cell_count, scenario.blocked_cell_count);

    cleanup_temp_dir(&output_root);
    cleanup_temp_dir(&criterion_root);
}

#[test]
fn prepared_v2_capture_reports_admission_states_explicitly() {
    let pack =
        prepared_admission_smoke_pack(&load_any_angle_baseline_corpus_v2().expect("v2 corpus"));
    let output_root = fresh_temp_dir("any-angle-v2-prepared-output");
    let output_path = output_root.join("prepared-v2-smoke.json");

    capture_prepared_any_angle_promotion_report::capture_prepared_any_angle_promotion_report(
        pack.clone(),
        &fresh_temp_dir("any-angle-v2-prepared-criterion-empty"),
        &output_path,
    )
    .expect("prepared capture without criterion should still report admission");

    let raw = fs::read_to_string(&output_path).expect("prepared report");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    assert_eq!(
        value
            .get("format_version")
            .and_then(serde_json::Value::as_u64),
        Some(u64::from(ANY_ANGLE_V2_REPORT_FORMAT_VERSION))
    );

    let scenarios = value
        .get("scenarios")
        .and_then(serde_json::Value::as_array)
        .expect("scenarios");
    assert_eq!(scenarios.len(), 3);

    let admitted = scenarios
        .iter()
        .filter(|scenario| {
            scenario.get("prepared_admission").and_then(|v| v.as_str()) == Some("measure")
        })
        .count();
    let deferred = scenarios
        .iter()
        .filter(|scenario| {
            scenario.get("prepared_admission").and_then(|v| v.as_str()) == Some("deferred-heavy")
        })
        .count();
    let unsupported = scenarios
        .iter()
        .filter(|scenario| {
            scenario.get("prepared_admission").and_then(|v| v.as_str()) == Some("unsupported")
        })
        .count();

    assert_eq!(admitted, 1);
    assert_eq!(deferred, 1);
    assert_eq!(unsupported, 1);

    for scenario in scenarios {
        let admission = scenario
            .get("prepared_admission")
            .and_then(serde_json::Value::as_str)
            .expect("admission");
        let timing_measured = scenario
            .get("timing_measured")
            .and_then(serde_json::Value::as_bool)
            .expect("timing_measured");
        if admission != "measure" {
            assert!(!timing_measured);
            assert!(scenario.get("measurements").is_none());
        }
    }

    cleanup_temp_dir(&output_root);
}

#[test]
fn prepared_v2_capture_timing_phases_are_labeled_when_criterion_exists() {
    let source_pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus");
    let scenario = source_pack
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == "aa-v2-direct-los-short-32")
        .cloned()
        .expect("small admitted scenario");
    let pack = AnyAngleBenchmarkPack {
        pack_id: source_pack.pack_id,
        format_version: source_pack.format_version,
        scenarios: vec![scenario],
    };
    let criterion_root = fresh_temp_dir("any-angle-v2-prepared-criterion");
    let output_root = fresh_temp_dir("any-angle-v2-prepared-phases-output");
    let output_path = output_root.join("prepared-v2-phases.json");

    for scenario in &pack.scenarios {
        let path = &scenario.benchmark_path;
        write_estimates(
            &criterion_root,
            &format!("prepared-any-angle-grid-preprocess/{path}"),
            100_000.0,
        );
        write_estimates(
            &criterion_root,
            &format!("prepared-any-angle-grid-repeated-query/{path}"),
            10_000.0,
        );
        write_estimates(
            &criterion_root,
            &format!("prepared-any-angle-grid-batch-32/{path}"),
            120_000.0,
        );
    }

    capture_prepared_any_angle_promotion_report::capture_prepared_any_angle_promotion_report(
        pack,
        &criterion_root,
        &output_path,
    )
    .expect("prepared capture with criterion");

    let raw = fs::read_to_string(&output_path).expect("prepared report");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let measurements = value
        .get("scenarios")
        .and_then(serde_json::Value::as_array)
        .expect("scenarios")
        .iter()
        .find(|scenario| {
            scenario
                .get("prepared_admission")
                .and_then(serde_json::Value::as_str)
                == Some("measure")
        })
        .and_then(|scenario| scenario.get("measurements"))
        .and_then(serde_json::Value::as_array)
        .expect("measure scenario measurements");
    let phases = measurements
        .iter()
        .filter_map(|entry| {
            entry
                .get("timing_phase")
                .and_then(serde_json::Value::as_str)
        })
        .collect::<Vec<_>>();
    assert!(phases.contains(&"prepared-preprocess"));
    assert!(phases.contains(&"warm-repeated-query"));
    assert!(phases.contains(&"warm-batch-32"));

    let modes = measurements
        .iter()
        .filter_map(|entry| entry.get("query_mode").and_then(serde_json::Value::as_str))
        .collect::<Vec<_>>();
    assert!(modes.contains(&"preprocess"), "modes: {modes:?}");
    assert!(modes.contains(&"warm-repeated"), "modes: {modes:?}");
    assert!(modes.contains(&"warm-batch-32"), "modes: {modes:?}");

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[test]
fn v2_report_schema_shape_is_stable() {
    let output_root = fresh_temp_dir("any-angle-v2-schema-output");
    let output_path = output_root.join("schema-shape.json");
    let pack = v2_smoke_pack(&load_any_angle_baseline_corpus_v2().expect("v2 corpus"));

    capture_benchmark_report::capture_any_angle_oracle_v2_report(
        pack,
        V2_MANIFEST_PATH,
        &output_path,
    )
    .expect("oracle capture");

    let raw = fs::read_to_string(&output_path).expect("report");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    for key in [
        "format_version",
        "scenario_metadata_version",
        "benchmark_command",
        "algorithm",
        "pack_id",
        "manifest_path",
        "captured_at_epoch_seconds",
        "evidence_role",
        "capture_environment",
        "algorithm_disclaimer",
        "scenarios",
    ] {
        assert!(value.get(key).is_some(), "missing top-level key {key}");
    }

    let scenario = value
        .get("scenarios")
        .and_then(serde_json::Value::as_array)
        .and_then(|entries| entries.first())
        .expect("scenario");
    for key in [
        "benchmark_id",
        "scenario_id",
        "scenario_metadata",
        "result_found",
        "visited_nodes",
        "visited_nodes_label",
        "solver_role",
        "solver_diagnostics",
        "timing_measured",
    ] {
        assert!(scenario.get(key).is_some(), "missing scenario key {key}");
    }

    cleanup_temp_dir(&output_root);
}

fn prepared_admission_smoke_pack(pack: &AnyAngleBenchmarkPack) -> AnyAngleBenchmarkPack {
    let scenarios = ["aa-v2-open-32", "aa-v2-open-64", "aa-v2-open-128"]
        .into_iter()
        .map(|scenario_id| {
            pack.scenarios
                .iter()
                .find(|scenario| scenario.scenario_id == scenario_id)
                .cloned()
                .unwrap_or_else(|| panic!("missing admission smoke scenario {scenario_id}"))
        })
        .collect();
    AnyAngleBenchmarkPack {
        pack_id: pack.pack_id.clone(),
        format_version: pack.format_version,
        scenarios,
    }
}

fn v2_smoke_pack(pack: &AnyAngleBenchmarkPack) -> AnyAngleBenchmarkPack {
    v2_smoke_pack_from(pack, true)
}

fn v2_smoke_portfolio_pack(pack: &AnyAngleBenchmarkPack) -> AnyAngleBenchmarkPack {
    v2_smoke_pack_from(pack, false)
}

fn v2_smoke_pack_from(
    pack: &AnyAngleBenchmarkPack,
    include_no_path: bool,
) -> AnyAngleBenchmarkPack {
    let scenarios: Vec<AnyAngleBenchmarkScenario> = pack
        .scenarios
        .iter()
        .filter(|scenario| {
            if scenario.slice == "v2-direct-los" {
                return scenario.scenario_id == "aa-v2-direct-los-short-32";
            }
            if include_no_path && scenario.slice == "v2-no-path" {
                return true;
            }
            scenario.scenario_id == "aa-v2-density-0" || scenario.scenario_id == "aa-v2-open-32"
        })
        .cloned()
        .collect();
    assert!(
        !scenarios.is_empty(),
        "v2 smoke slice should include direct-los, optional no-path, and small open scenarios"
    );
    AnyAngleBenchmarkPack {
        pack_id: pack.pack_id.clone(),
        format_version: pack.format_version,
        scenarios,
    }
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-any-angle-v2-capture-{label}-{}",
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).expect("temp dir should be created");
    path
}

fn cleanup_temp_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("temp dir should be removed");
    }
}

fn write_estimates(root: &Path, benchmark_id: &str, slope_point_estimate: f64) {
    let estimates_path = root
        .join(benchmark_id.replace('/', "_"))
        .join("new")
        .join("estimates.json");
    fs::create_dir_all(
        estimates_path
            .parent()
            .expect("estimates.json parent directory should exist"),
    )
    .expect("criterion estimate directory should be created");

    let median_point_estimate = slope_point_estimate - 2_500.0;
    let estimates = format!(
        r#"{{
  "median": {{
    "confidence_interval": {{
      "lower_bound": {median_lower},
      "upper_bound": {median_upper}
    }},
    "point_estimate": {median}
  }},
  "slope": {{
    "confidence_interval": {{
      "lower_bound": {slope_lower},
      "upper_bound": {slope_upper}
    }},
    "point_estimate": {slope}
  }}
}}"#,
        median_lower = median_point_estimate - 500.0,
        median_upper = median_point_estimate + 500.0,
        median = median_point_estimate,
        slope_lower = slope_point_estimate - 1_000.0,
        slope_upper = slope_point_estimate + 1_000.0,
        slope = slope_point_estimate,
    );
    fs::write(&estimates_path, estimates).expect("estimates should be written");
    fs::write(
        estimates_path.with_file_name("benchmark.json"),
        format!(r#"{{"full_id":"{benchmark_id}"}}"#),
    )
    .expect("benchmark identity should be written");
}
