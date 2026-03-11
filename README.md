# Condor

Condor is a small Rust pathfinding library scaffold meant for iterative algorithm work and benchmark bake-offs.

Current baseline:
- Rust `stable` toolchain with edition `2024`
- One working `Bfs` implementation
- One Criterion benchmark target at `benches/baseline.rs`
- One exploratory loop scaffold under `loops/pathfinding-algorithm-bakeoff/`

Useful commands:
- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
