//! Reports Anya row-interval promotion gate metrics against the v0 forwarding baseline.
//!
//! ```sh
//! cargo run --example evaluate_anya_promotion_gate
//! ```

use std::collections::BTreeMap;

use condor::{
    AnyAnglePathfinder, Anya, ThetaStar,
    any_angle::{load_any_angle_benchmark_pack, load_any_angle_benchmark_pack_v1},
};

#[derive(Debug, Default)]
struct GateReport {
    correctness_mismatches: usize,
    open_regressions: usize,
    wall_improvements: Vec<f64>,
    max_anya_visited: usize,
    max_theta_visited: usize,
}

fn main() {
    let v0 = load_any_angle_benchmark_pack().expect("v0 pack");
    let v1 = load_any_angle_benchmark_pack_v1().expect("v1 pack");
    let mut report = GateReport::default();

    for scenario in v0.scenarios.iter().chain(v1.scenarios.iter()) {
        let anya = Anya
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        let theta = ThetaStar
            .search(&scenario.grid, scenario.request)
            .expect("valid request");

        if anya.is_found() != theta.is_found() {
            report.correctness_mismatches += 1;
            eprintln!(
                "reachability mismatch on {}: anya={} theta={}",
                scenario.scenario_id,
                anya.is_found(),
                theta.is_found()
            );
            continue;
        }
        if !anya.is_found() {
            continue;
        }

        let anya_cost = anya.path().expect("path").cost();
        let theta_cost = theta.path().expect("path").cost();
        if anya_cost > theta_cost + 1e-9 {
            report.correctness_mismatches += 1;
            eprintln!(
                "cost regression on {}: anya {anya_cost} > theta {theta_cost}",
                scenario.scenario_id
            );
        }

        report.max_anya_visited = report.max_anya_visited.max(anya.stats().visited_nodes);
        report.max_theta_visited = report.max_theta_visited.max(theta.stats().visited_nodes);

        if (scenario.family.contains("open") || scenario.scenario_id.contains("open"))
            && anya_cost > theta_cost * 1.10 + 1e-9
        {
            report.open_regressions += 1;
        }
        if (scenario.family.contains("wall") || scenario.scenario_id.contains("wall"))
            && theta_cost > 1e-12
        {
            report
                .wall_improvements
                .push((theta_cost - anya_cost) / theta_cost);
        }
    }

    let summary = BTreeMap::from([
        (
            "correctness_mismatches",
            report.correctness_mismatches.to_string(),
        ),
        ("open_regressions", report.open_regressions.to_string()),
        (
            "wall_mean_improvement_fraction",
            format_mean(&report.wall_improvements),
        ),
        ("max_anya_visited", report.max_anya_visited.to_string()),
        ("max_theta_visited", report.max_theta_visited.to_string()),
        (
            "scratch_bytes_ratio_cap",
            format!(
                "{:.3}",
                (report.max_anya_visited as f64) / (report.max_theta_visited.max(1) as f64)
            ),
        ),
    ]);

    println!("Anya promotion gate (report-only; timing not measured here):");
    for (key, value) in summary {
        println!("  {key}: {value}");
    }
    println!(
        "\nNote: geometric-mean runtime speedup requires Criterion capture; \
         this example checks reachability/cost parity and expansion proxies only."
    );
}

fn format_mean(samples: &[f64]) -> String {
    if samples.is_empty() {
        return "n/a".to_string();
    }
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    format!("{mean:.4}")
}
