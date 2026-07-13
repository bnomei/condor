# Repository Agent Instructions

## Rust Hygiene

Before handing work back, agents must run these commands from the repository root:

- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

Agents must not leave outstanding `rustfmt` or `clippy` issues behind. If either command reports a problem, fix it before concluding the task. If a clean run is blocked by unrelated breakage, report the blocker explicitly instead of claiming the repository is clean.

## Resource-safe validation

Condor has many integration-test targets and a few intentionally expensive
oracle differentials. Do not run broad test, Clippy, or Criterion commands on
every edit.

- Use the checked-in `Justfile` recipes rather than recreating commands by
  hand: `just test-fast <target>`, `just clippy-target <target>`, and
  `just format-check` are the normal edit-loop tier.
- Before handoff, run the relevant nextest targets plus the required formatting
  and Clippy gates. The full `--all-targets` Clippy gate belongs at the final
  validation boundary, not the edit loop.
- The exhaustive any-angle oracle tests are ignored by default. Run one only
  when exact differential evidence is required:
  `just test-oracle <test-name>`.
- Benchmarks are evidence collection, not normal validation. Never use plain
  `cargo bench`; select the owning lane, for example
  `just bench-any-angle-v2 -- <Criterion args>`. Compile a single lane without
  taking measurements with `just bench-compile-one <lane>`; only
  `just bench-compile-all` builds every benchmark binary.
- Test targets are intentionally grouped by work domain: `grid_core`,
  `any_angle`, `grid_preprocessing`, `continuous`, `navmesh`, `replanning`,
  `benchmark_metadata`, `product_surface`, `story`, and `mapf`. Keep new tests
  in the narrowest matching target rather than adding another auto-discovered
  root. Stress evidence is opt-in: `just test-story-stress`.
- `cargo nextest` does not run doctests. `just test-full` and `just ci` retain
  `cargo test --doc` as the full CI/final-validation tier.
