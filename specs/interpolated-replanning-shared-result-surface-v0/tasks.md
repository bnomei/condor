# Tasks -- interpolated-replanning-shared-result-surface-v0

- [x] T001 Add a shared interpolated replanning path-outcome helper surface in
      `src/replanning.rs` and export it from `src/lib.rs` without changing
      existing search semantics.
- [x] T002 Reuse the shared helper in `examples/capture_replan_report.rs` so
      fixed-goal and moving-goal report capture stop duplicating path-bearing
      result folding.
- [x] T003 Add packet tests covering helper classification and reuse across
      direct constructors plus fixed-goal and moving-goal `FieldDStar` lanes.
- [x] T004 Sync spec, loop, and grand-plan control-plane artifacts for the new
      bounded replanning rebundling descendant.
