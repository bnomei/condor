use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::any_angle::{
    AnyAngleBenchmarkPack, AnyAngleBenchmarkScenario, load_any_angle_baseline_corpus_v2,
};
use condor::{AnyAnglePathfinder, ThetaStar};

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

#[path = "../examples/support/benchmark_report_support.rs"]
#[allow(dead_code)]
mod benchmark_report_support;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

const V2_MANIFEST_PATH: &str = "fixtures/any_angle_baseline_corpus_v2.toml";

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
            "{}-any-angle-baseline-corpus-v2-alpha-smoke.json",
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
        assert_eq!(report.pack_id, "any-angle-baseline-corpus-v2-alpha");
        assert_eq!(report.manifest_path, V2_MANIFEST_PATH);
        assert_eq!(report.scenarios.len(), pack.scenarios.len());

        for scenario in &report.scenarios {
            assert_eq!(scenario.movement_model, "any-angle-grid");
            assert!(!scenario.visited_nodes_label.is_empty());
            assert!(!scenario.solver_role.is_empty());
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

    let theta_output = output_root.join("theta-star-any-angle-baseline-corpus-v2-alpha-smoke.json");
    let lazy_output =
        output_root.join("lazy-theta-star-any-angle-baseline-corpus-v2-alpha-smoke.json");
    let anya_output = output_root.join("anya-any-angle-baseline-corpus-v2-alpha-smoke.json");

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
                return true;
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
