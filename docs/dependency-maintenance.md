# Dependency Maintenance

Condor keeps dependency automation intentionally small and low-noise while the
crate API is still stabilizing.

## Security advisory gate

CI runs `cargo audit --deny warnings` for pull requests, pushes to `main`, a
weekly scheduled check, and manual workflow dispatches. The gate reports RustSec
advisories and fails when a dependency in `Cargo.lock` has an unignored warning.

The project does not maintain broad dependency allow/deny policy yet. Add a
policy tool such as `cargo-deny` only when there is a concrete recurring need
for license, source, duplicate-version, or banned-crate enforcement.

## Updating dependencies

- Prefer small dependency updates that are easy to review.
- Commit `Cargo.lock` whenever dependency resolution changes.
- Run `cargo update -p <crate>` for targeted updates when responding to a single
  advisory or compatibility issue.
- Run the repository checks from the root before requesting review:
  - `cargo fmt --all`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo audit --deny warnings`
- If an advisory cannot be fixed immediately, document the reason in the pull
  request and prefer a narrow RustSec ignore with an expiry and tracking issue
  over a permanent suppression.
