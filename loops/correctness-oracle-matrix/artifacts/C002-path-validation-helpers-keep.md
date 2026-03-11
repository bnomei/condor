# C002 Path Validation Helpers Keep

Captured for `correctness-oracle-matrix/C002`.

## Hypothesis

Once the shared correctness pack covers three algorithms, extracting reusable
path-validation helpers will reduce duplicated oracle logic and make later
algorithm additions cheaper without changing the current correctness policy.

## Validation

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

- Added `tests/support/mod.rs` with shared helpers for:
  - found-path extraction
  - exact path-cost assertions
  - no-path assertions
  - cardinal valid-path assertions
- Refactored `tests/correctness_fixture_pack_v0.rs` to use the shared helpers
  without weakening any existing oracle expectations.
- Kept exact-shape and structural fixture-specific assertions local to the test
  cases so the helper surface stays reusable rather than over-specialized.

## Decision

- Keep the shared path-validation helper surface.
- Emit and close `path-validation-helpers-v0` as a bounded correctness-support
  packet.
- Leave manifest-aware correctness expansion and weighted fixtures for later
  cycles instead of broadening helper scope now.
