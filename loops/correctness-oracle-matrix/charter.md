# Charter -- correctness-oracle-matrix

Meta:
- Loop: correctness-oracle-matrix -- correctness and oracle matrix
- Kind: explore
- Status: ready
- Depends on: none
- Mutable surfaces:
  - `docs/`
  - `loops/correctness-oracle-matrix/`
  - `tests/`
  - `fixtures/`
- Fixed surfaces:
  - benchmark claims
  - external corpora acquisition
- Resource locks:
  - none

## Objective
- Define the correctness matrix that all algorithms must satisfy, including reachability, path optimality, tie handling, and movement-mode assumptions.

## Success metric
- Primary metric: a stable `v0` correctness taxonomy and oracle strategy
- Secondary metrics:
  - ambiguity removed
  - fixture coverage breadth
  - replayability

## Baseline
- Source: the repo currently has only a couple of BFS unit tests and no project-wide oracle policy
- Value: no shared correctness matrix yet
- Comparison rule: keep changes that make correctness rules clearer and easier to operationalize in tests

## Evaluator
- Command(s):
  - `cargo test`
  - `rg -n "correct|oracle|fixture|path" docs loops src tests`
- Expected artifacts:
  - documented fixture classes
  - oracle strategy notes
  - clear rule for what counts as a valid shortest path
- Time budget: one oracle question or one fixture-class refinement per cycle

## Keep / Revert Rule
- Keep if:
  - the cycle reduces correctness ambiguity or makes future tests easier to derive
- Revert if:
  - the cycle adds cases without clarifying the oracle or movement assumptions

## Promotion Gate
- Emit a spec once the fixture schema, oracle approach, or test harness work becomes bounded enough to implement cleanly.

## Stop Conditions
- movement rules remain undecided
- the loop starts trying to tune benchmark metrics instead of correctness
- external map sourcing becomes the dominant task

## Emit spec if
- the first correctness fixture pack is ready to implement
- tie-handling or path validation rules become stable enough for shared test helpers
