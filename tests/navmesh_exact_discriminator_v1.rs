#[path = "support/mod.rs"]
mod support;

use condor::navmesh::{
    NavmeshDiscriminatorOracle, NavmeshQueryResult, load_navmesh_exact_discriminator_pack,
};
use condor::{
    NavmeshPathfinder, NavmeshSearchError, Polyanya, PreparedNavmeshBuilder, TRAStarBuilder,
};
use support::navmesh_exact_oracle::{
    MAX_CORRIDOR_ORACLE_CELLS, NavmeshCornerVisibilityOracle, NavmeshCorridorWitnessEnumerator,
    NavmeshOracleOutcome, cost_equal, generate_convex_ladder, generate_traffic_trace,
    segment_predicates_agree,
};

fn require_navmesh_oracle_scale_opt_in() {
    assert!(
        std::env::var_os("CONDOR_NAVMESH_ORACLE_SCALE").is_some(),
        "set CONDOR_NAVMESH_ORACLE_SCALE=1 before running expensive navmesh oracle scale differentials"
    );
}

fn fixture<'a>(
    pack: &'a condor::navmesh::NavmeshExactDiscriminatorPack,
    fixture_id: &str,
) -> &'a condor::navmesh::NavmeshDiscriminatorFixture {
    pack.fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == fixture_id)
        .unwrap_or_else(|| panic!("missing discriminator fixture {fixture_id}"))
}

#[test]
fn discriminator_pack_loads_and_validates_witnesses() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    assert_eq!(pack.pack_id, "navmesh-exact-discriminator-pack-v1-alpha");
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.generator_seeds.ladder, 42);
    assert_eq!(pack.generator_seeds.traffic, 7);
    assert!(pack.fixtures.len() >= 20);
}

#[test]
fn segment_predicates_agree_on_frozen_fixtures() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    for fixture in &pack.fixtures {
        if matches!(
            fixture.oracle,
            NavmeshDiscriminatorOracle::InvalidStart | NavmeshDiscriminatorOracle::InvalidGoal
        ) {
            continue;
        }
        let nodes = corner_nodes_for_fixture(fixture);
        for left in 0..nodes.len() {
            for right in left + 1..nodes.len() {
                assert!(
                    segment_predicates_agree(&fixture.navmesh, nodes[left], nodes[right]),
                    "segment predicate mismatch on {}",
                    fixture.fixture_id
                );
            }
        }
    }
}

#[test]
fn corner_oracle_and_bounded_corridor_witnesses_agree_on_frozen_small_fixtures() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;
    let funnel = NavmeshCorridorWitnessEnumerator;

    for fixture in &pack.fixtures {
        if fixture.navmesh.cells().len() > MAX_CORRIDOR_ORACLE_CELLS {
            continue;
        }
        if matches!(
            fixture.oracle,
            NavmeshDiscriminatorOracle::InvalidStart | NavmeshDiscriminatorOracle::InvalidGoal
        ) {
            continue;
        }

        let corner_outcome = corner.search(&fixture.navmesh, fixture.query);
        let funnel_outcome = funnel.search(&fixture.navmesh, fixture.query);
        assert_oracle_agreement(
            &corner_outcome,
            &funnel_outcome,
            &fixture.fixture_id,
            "corner",
            "corridor-funnel",
        );
    }
}

#[test]
fn corner_oracle_matches_manifest_on_frozen_fixtures() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;

    for fixture in &pack.fixtures {
        let outcome = corner.search(&fixture.navmesh, fixture.query);
        match &fixture.oracle {
            NavmeshDiscriminatorOracle::ExactPath { expected_cost, .. }
            | NavmeshDiscriminatorOracle::ExactCost { expected_cost, .. } => {
                let NavmeshOracleOutcome::Found { cost, path } = outcome else {
                    panic!(
                        "oracle should find a path for reachable fixture {}",
                        fixture.fixture_id
                    );
                };
                assert!(
                    cost_equal(cost, *expected_cost),
                    "oracle cost mismatch on {}: oracle {cost}, expected {expected_cost}",
                    fixture.fixture_id
                );
                assert!(
                    fixture.navmesh.path_is_walkable(&path),
                    "oracle path should be walkable on {}",
                    fixture.fixture_id
                );
            }
            NavmeshDiscriminatorOracle::NoPath => {
                assert!(
                    matches!(outcome, NavmeshOracleOutcome::NoPath),
                    "oracle should report no path on {}",
                    fixture.fixture_id
                );
            }
            NavmeshDiscriminatorOracle::InvalidStart => {
                assert!(matches!(outcome, NavmeshOracleOutcome::InvalidStart));
            }
            NavmeshDiscriminatorOracle::InvalidGoal => {
                assert!(matches!(outcome, NavmeshOracleOutcome::InvalidGoal));
            }
        }
    }
}

#[test]
fn polyanya_matches_corner_oracle_on_frozen_fixtures() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;
    let polyanya = Polyanya;

    for fixture in &pack.fixtures {
        let corner_outcome = corner.search(&fixture.navmesh, fixture.query);
        let polyanya_result = polyanya.search(&fixture.navmesh, fixture.query);

        match corner_outcome {
            NavmeshOracleOutcome::Found { cost, .. } => {
                let polyanya_result =
                    polyanya_result.expect("polyanya should accept reachable fixture");
                assert!(
                    polyanya_result.is_found(),
                    "polyanya should find a path on {}",
                    fixture.fixture_id
                );
                let path = polyanya_result.path().expect("polyanya path");
                assert!(
                    fixture.navmesh.path_is_walkable(path.points()),
                    "polyanya path should be walkable on {}",
                    fixture.fixture_id
                );
                let poly_cost = path.cost();
                assert!(
                    cost_equal(poly_cost, cost),
                    "polyanya cost mismatch on {}: polyanya {poly_cost}, oracle {cost}",
                    fixture.fixture_id
                );
            }
            NavmeshOracleOutcome::NoPath => {
                let polyanya_result =
                    polyanya_result.expect("polyanya should accept valid no-path fixture");
                assert!(
                    !polyanya_result.is_found(),
                    "polyanya should report no path on {}",
                    fixture.fixture_id
                );
            }
            NavmeshOracleOutcome::InvalidStart => {
                assert!(
                    matches!(
                        polyanya_result,
                        Err(NavmeshSearchError::InvalidStart { .. })
                    ),
                    "polyanya should reject invalid start on {}",
                    fixture.fixture_id
                );
            }
            NavmeshOracleOutcome::InvalidGoal => {
                assert!(
                    matches!(polyanya_result, Err(NavmeshSearchError::InvalidGoal { .. })),
                    "polyanya should reject invalid goal on {}",
                    fixture.fixture_id
                );
            }
        }
    }
}

#[test]
fn tra_star_evidence_cases_are_documented() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;
    let evidence: Vec<_> = pack
        .fixtures
        .iter()
        .filter(|fixture| fixture.tra_star_evidence)
        .collect();

    assert!(
        evidence.len() >= 3,
        "discriminator pack should include at least three TRA* evidence fixtures"
    );

    for fixture in evidence {
        let documented = fixture
            .documented_tra_star_cost
            .expect("TRA* evidence fixture should record documented_tra_star_cost");
        let expected = match &fixture.oracle {
            NavmeshDiscriminatorOracle::ExactPath { expected_cost, .. }
            | NavmeshDiscriminatorOracle::ExactCost { expected_cost, .. } => *expected_cost,
            other => panic!(
                "TRA* evidence fixture {} should be reachable, got {other:?}",
                fixture.fixture_id
            ),
        };
        assert!(
            documented > expected,
            "frozen TRA* evidence on {} should document a larger cost than the oracle optimum",
            fixture.fixture_id
        );

        let corner_outcome = corner.search(&fixture.navmesh, fixture.query);
        let NavmeshOracleOutcome::Found {
            cost: oracle_cost, ..
        } = corner_outcome
        else {
            panic!(
                "TRA* evidence fixture {} should be reachable by the oracle",
                fixture.fixture_id
            );
        };
        assert!(
            cost_equal(oracle_cost, expected),
            "oracle should match frozen optimum on {}",
            fixture.fixture_id
        );

        let tra = TRAStarBuilder
            .preprocess(&fixture.navmesh)
            .expect("tra-star should prepare")
            .search(fixture.query)
            .expect("tra-star request should be valid");
        assert!(
            tra.is_found(),
            "tra-star should find a path on {}",
            fixture.fixture_id
        );
        let tra_path = tra.path().expect("tra-star path");
        assert!(
            fixture.navmesh.path_is_walkable(tra_path.points()),
            "tra-star path should be walkable on {}",
            fixture.fixture_id
        );
        let _current_cost = tra_path.cost();
    }
}

#[test]
fn mutation_corrupted_portal_choice_changes_oracle_cost() {
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;
    let baseline = fixture(&pack, "equal-hop-wide-portal-trap");
    let baseline_cost = match corner.search(&baseline.navmesh, baseline.query) {
        NavmeshOracleOutcome::Found { cost, .. } => cost,
        other => panic!("baseline should be reachable, got {other:?}"),
    };

    let mut navmesh = baseline.navmesh.clone();
    let portals = navmesh.portals().to_vec();
    let top_portal = portals[0];
    let bottom_portal = portals[1];
    navmesh = condor::Navmesh::new(navmesh.cells().to_vec(), vec![top_portal, bottom_portal]);
    navmesh.validate().expect("mutated navmesh should validate");

    let mutated_cost = match corner.search(&navmesh, baseline.query) {
        NavmeshOracleOutcome::Found { cost, .. } => cost,
        NavmeshOracleOutcome::NoPath => f64::INFINITY,
        other => panic!("unexpected mutated outcome: {other:?}"),
    };

    assert!(
        mutated_cost > baseline_cost || !cost_equal(mutated_cost, baseline_cost),
        "removing aligned portals should not silently preserve the optimum"
    );
}

#[test]
#[ignore = "expensive generated ladder differential; run with CONDOR_NAVMESH_ORACLE_SCALE=1 and --ignored"]
fn generated_ladder_matches_oracle() {
    require_navmesh_oracle_scale_opt_in();
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;

    for cell_count in [16usize, 64] {
        let (navmesh, query) = generate_convex_ladder(cell_count, pack.generator_seeds.ladder);
        let outcome = corner.search(&navmesh, query);
        assert!(
            matches!(outcome, NavmeshOracleOutcome::Found { .. }),
            "generated ladder with {cell_count} cells should be reachable"
        );
    }
}

#[test]
#[ignore = "expensive generated traffic differential; run with CONDOR_NAVMESH_ORACLE_SCALE=1 and --ignored"]
fn generated_traffic_matches_oracle() {
    require_navmesh_oracle_scale_opt_in();
    let pack = load_navmesh_exact_discriminator_pack().expect("discriminator pack should load");
    let corner = NavmeshCornerVisibilityOracle;
    let (navmesh, queries) = generate_traffic_trace(pack.generator_seeds.traffic, 8);

    for (index, query) in queries.into_iter().enumerate() {
        let outcome = corner.search(&navmesh, query);
        match navmesh.query(query) {
            NavmeshQueryResult::Connected { .. } => {
                assert!(
                    matches!(outcome, NavmeshOracleOutcome::Found { .. }),
                    "traffic query {index} should be reachable"
                );
            }
            NavmeshQueryResult::NoPath { .. } => {
                assert!(
                    matches!(outcome, NavmeshOracleOutcome::NoPath),
                    "traffic query {index} should be no-path"
                );
            }
            NavmeshQueryResult::InvalidStart => {
                assert!(matches!(outcome, NavmeshOracleOutcome::InvalidStart));
            }
            NavmeshQueryResult::InvalidGoal => {
                assert!(matches!(outcome, NavmeshOracleOutcome::InvalidGoal));
            }
        }
    }
}

fn assert_oracle_agreement(
    left: &NavmeshOracleOutcome,
    right: &NavmeshOracleOutcome,
    fixture_id: &str,
    left_name: &str,
    right_name: &str,
) {
    match (left, right) {
        (
            NavmeshOracleOutcome::Found {
                cost: left_cost, ..
            },
            NavmeshOracleOutcome::Found {
                cost: right_cost, ..
            },
        ) => assert!(
            cost_equal(*left_cost, *right_cost),
            "{left_name} and {right_name} disagree on {fixture_id}: {left_cost} vs {right_cost}"
        ),
        (NavmeshOracleOutcome::NoPath, NavmeshOracleOutcome::NoPath) => {}
        (NavmeshOracleOutcome::InvalidStart, NavmeshOracleOutcome::InvalidStart) => {}
        (NavmeshOracleOutcome::InvalidGoal, NavmeshOracleOutcome::InvalidGoal) => {}
        _ => panic!(
            "{left_name} and {right_name} reachability disagree on {fixture_id}: {left:?} vs {right:?}"
        ),
    }
}

fn corner_nodes_for_fixture(
    fixture: &condor::navmesh::NavmeshDiscriminatorFixture,
) -> Vec<condor::polygonal::Point2> {
    let mut nodes = vec![fixture.query.start, fixture.query.goal];
    for cell in fixture.navmesh.cells() {
        nodes.extend_from_slice(cell.vertices());
    }
    for portal in fixture.navmesh.portals() {
        nodes.push(portal.start);
        nodes.push(portal.end);
    }
    nodes
}
