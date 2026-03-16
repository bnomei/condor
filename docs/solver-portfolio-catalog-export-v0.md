# Solver Portfolio Catalog Export v0

`capture_solver_portfolio_catalog` is the canonical ecosystem-facing export for
the landed solver portfolio catalog.

Use it when a doc generator, website, or external integration needs the current
solver recommendation matrix in machine-readable form.

## Command

```sh
cargo run --example capture_solver_portfolio_catalog
```

Default output path:

```text
artifacts/solver-portfolios/solver-portfolio-catalog-v0.json
```

Optional override:

```sh
cargo run --example capture_solver_portfolio_catalog -- /tmp/portfolio.json
```

## Export shape

Each JSON row includes:

- `use_case`
- `solver`
- `integration_surface`
- `status`
- `rationale`
- `next_step`

The export is derived from `SolverPortfolio::catalog()`, so it stays aligned
with the landed Rust-side recommendation surface instead of maintaining a
second manually curated matrix.
