use std::time::Duration;

use super::*;

struct Streets<'a>(&'a [&'a [(usize, usize, u64)]]);

impl RoadGraph for Streets<'_> {
    fn lane_count(&self) -> usize {
        self.0.len()
    }

    fn turns_from(&self, arrival: usize) -> impl Iterator<Item = RoadTurn> {
        self.0[arrival]
            .iter()
            .map(|&(connector, arrival, cost)| RoadTurn {
                connector,
                arrival,
                cost,
            })
    }
}

#[test]
fn weighted_starts_parallel_turns_and_tied_goals_keep_the_exact_connectors() {
    let roads = Streets(&[
        &[(4, 3, 1)],
        &[(30, 2, 10), (21, 2, 2), (19, 2, 2)],
        &[(8, 4, 9), (9, 3, 9)],
        &[],
        &[],
    ]);
    let run = |limit| {
        RoadDijkstra.search(
            &roads,
            RoadRequest {
                starts: &[(0, 90), (1, 5), (1, 1), (1, 2)],
                goals: &[4, 3],
                budget: SearchBudget::max_expansions(limit),
            },
        )
    };

    let outcome = run(3).unwrap();
    assert_eq!(outcome.cost(), Some(12));
    assert_eq!(outcome.visited_nodes(), 3);
    assert_eq!(
        outcome.path(),
        Some(&RoadPath {
            start: 1,
            connectors: vec![21, 9],
            end: 3,
            cost: 12,
        })
    );
    assert_eq!(
        run(2),
        Err(RoadError::BudgetExhausted(BudgetExhausted::Expansions {
            limit: 2,
            expansions: 2,
        }))
    );
}

#[test]
fn zero_cost_cycle_preserves_the_first_predecessor_when_a_start_is_improved() {
    let roads = Streets(&[&[(12, 2, 0)], &[(11, 2, 0)], &[(15, 0, 0), (10, 3, 0)], &[]]);
    let outcome = RoadDijkstra
        .search(
            &roads,
            RoadRequest {
                starts: &[(1, 0), (0, 0), (2, 9)],
                goals: &[3],
                budget: SearchBudget::max_expansions(4),
            },
        )
        .unwrap();
    assert_eq!(
        outcome.path(),
        Some(&RoadPath {
            start: 0,
            connectors: vec![12, 10],
            end: 3,
            cost: 0,
        })
    );
    assert_eq!(outcome.visited_nodes(), 4);
}

#[test]
fn a_start_at_the_goal_still_requires_one_settlement() {
    let roads = Streets(&[&[]]);
    let run = |budget| {
        RoadDijkstra.search(
            &roads,
            RoadRequest {
                starts: &[(0, u64::MAX)],
                goals: &[0],
                budget,
            },
        )
    };
    assert_eq!(
        run(SearchBudget::max_expansions(1)),
        Ok(SearchOutcome::found(
            RoadPath {
                start: 0,
                connectors: vec![],
                end: 0,
                cost: u64::MAX,
            },
            RoadStats { settled: 1 },
        ))
    );
    assert_eq!(
        run(SearchBudget::max_expansions(0)),
        Err(RoadError::BudgetExhausted(BudgetExhausted::Expansions {
            limit: 0,
            expansions: 0,
        }))
    );
    assert_eq!(
        run(SearchBudget::max_duration(Duration::ZERO)),
        Err(RoadError::BudgetExhausted(BudgetExhausted::Duration {
            limit: Duration::ZERO,
        }))
    );
}

#[test]
fn only_stale_entries_left_at_the_limit_means_no_path() {
    let roads = Streets(&[&[(5, 1, 7), (6, 1, 0)], &[(7, 1, 0)], &[]]);
    let result = RoadDijkstra.search(
        &roads,
        RoadRequest {
            starts: &[(0, 0)],
            goals: &[2],
            budget: SearchBudget::max_expansions(2),
        },
    );
    assert_eq!(result, Ok(SearchOutcome::no_path(RoadStats { settled: 2 })));
}

#[test]
fn all_endpoints_are_validated_but_only_examined_turns_are_checked() {
    let roads = Streets(&[&[(7, 2, 0)], &[]]);
    let run = |starts, goals| {
        RoadDijkstra.search(
            &roads,
            RoadRequest {
                starts,
                goals,
                budget: SearchBudget::UNLIMITED,
            },
        )
    };
    assert_eq!(run(&[], &[0]), Err(RoadError::EmptyStarts));
    assert_eq!(run(&[(0, 0)], &[]), Err(RoadError::EmptyGoals));
    assert_eq!(run(&[(0, 0), (3, 5)], &[0]), Err(RoadError::InvalidLane(3)));
    assert_eq!(run(&[(0, 0)], &[0, 4]), Err(RoadError::InvalidLane(4)));
    assert_eq!(run(&[(0, 0)], &[1]), Err(RoadError::InvalidLane(2)));
    assert_eq!(run(&[(0, 0)], &[0]).unwrap().cost(), Some(0));
}

#[test]
fn maximum_total_is_reachable_but_any_examined_overflow_is_an_error() {
    let run = |arrival, cost| {
        RoadDijkstra.search(
            &Streets(&[&[(usize::MAX, arrival, cost)], &[]]),
            RoadRequest {
                starts: &[(0, 1)],
                goals: &[1],
                budget: SearchBudget::UNLIMITED,
            },
        )
    };
    let outcome = run(1, u64::MAX - 1).unwrap();
    assert_eq!(outcome.cost(), Some(u64::MAX));
    assert_eq!(outcome.path().unwrap().connectors, [usize::MAX]);
    assert_eq!(run(1, u64::MAX), Err(RoadError::CostOverflow));
    assert_eq!(run(0, u64::MAX), Err(RoadError::CostOverflow));
}
