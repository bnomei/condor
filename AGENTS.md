# Repository Agent Instructions

## Rust Hygiene

Before handing work back, agents must run these commands from the repository root:

- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

Agents must not leave outstanding `rustfmt` or `clippy` issues behind. If either command reports a problem, fix it before concluding the task. If a clean run is blocked by unrelated breakage, report the blocker explicitly instead of claiming the repository is clean.
