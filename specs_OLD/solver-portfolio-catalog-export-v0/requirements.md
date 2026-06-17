# Requirements -- solver-portfolio-catalog-export-v0

## Scope

Expose one canonical machine-readable export for the landed solver portfolio
catalog so external tooling and docs consumers can consume the current
recommendation matrix without linking directly against Rust code.

## Requirements

R001. WHEN a user runs the canonical export example, THE SYSTEM SHALL write the
full current solver portfolio catalog to
`artifacts/solver-portfolios/solver-portfolio-catalog-v0.json`.

R002. WHEN the catalog export is written, THE SYSTEM SHALL emit one JSON row
per `SolverPortfolio::catalog()` entry containing `use_case`, `solver`,
`integration_surface`, `status`, `rationale`, and `next_step`.

R003. WHEN the catalog export is generated, THE SYSTEM SHALL derive the rows
from the landed `SolverPortfolio::catalog()` surface rather than maintaining a
second manually curated recommendation matrix.

R004. WHEN the packet lands, THE SYSTEM SHALL document the export command,
default artifact path, and intended ecosystem/tooling use.

R005. WHEN the export surface is validated, THE SYSTEM SHALL prove that the
generated JSON parses cleanly and preserves the current row count and watch/use
guidance.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT change solver
implementations, introduce runtime auto-dispatch, or widen into a universal
solver abstraction.
