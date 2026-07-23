use condor::{AnyAnglePathfinder, Anya};
use condor_bench::any_angle_packs::load_any_angle_generated_benchmark;

#[test]
fn generated_any_angle_benchmark_loads_with_generator_metadata() {
    let pack = load_any_angle_generated_benchmark().expect("v1 pack should load");
    assert_eq!(pack.pack_id, "any-angle-generated-benchmark");
    assert!(pack.scenarios.len() >= 8);
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.generator_kind.is_some()),
        "v1 pack should include generator-backed scenarios"
    );
}

#[test]
fn anya_solves_generated_benchmark_pack() {
    let pack = load_any_angle_generated_benchmark().expect("v1 pack should load");
    for scenario in &pack.scenarios {
        let result = Anya
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        assert!(
            result.is_found(),
            "anya should solve v1 scenario {}",
            scenario.scenario_id
        );
        let path = result.path().expect("path");
        for pair in path.points().windows(2) {
            assert!(
                condor::any_angle::has_line_of_sight(&scenario.grid, pair[0], pair[1]),
                "legal segment on {}",
                scenario.scenario_id
            );
        }
    }
}

#[test]
fn anya_wall_family_finds_legal_paths() {
    let pack = load_any_angle_generated_benchmark().expect("v1 pack should load");
    for scenario in pack.scenarios.iter().filter(|s| s.family == "aa-wall") {
        let anya = Anya
            .search(&scenario.grid, scenario.request)
            .expect("valid");
        assert!(anya.is_found(), "{}", scenario.scenario_id);
        let path = anya.path().expect("path");
        for pair in path.points().windows(2) {
            assert!(condor::any_angle::has_line_of_sight(
                &scenario.grid,
                pair[0],
                pair[1]
            ));
        }
    }
}
