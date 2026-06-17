# Requirements -- quickstart-suite-v0

## Scope

This packet defines one canonical onboarding suite for Condor's curated public
entrypoints so a new user can move from selection to first successful run
without reconstructing example coverage by hand.

## Requirements

R001. WHEN the quickstart suite lands, THE SYSTEM SHALL provide one canonical
quickstart doc linked from `README.md` that follows the curated entrypoint map
from `public-api-curation-v0`.

R002. WHEN the suite presents runnable examples, THE SYSTEM SHALL cover the
current endorsed use-now surfaces for grid search, exact polygonal search,
repeated polygonal fixed-source queries, exact navmesh routing, and the
solver-portfolio recommendation flow.

R003. WHEN the suite mentions expanding or watch-only lanes, THE SYSTEM SHALL
clearly separate them from the use-now quickstarts and SHALL NOT present
watch-only surfaces as settled onboarding defaults.

R004. WHEN the suite lands, THE SYSTEM SHALL reuse existing example and doc
surfaces wherever possible instead of rewriting the same guidance in parallel.

R005. WHEN the suite is validated, THE SYSTEM SHALL prove that the documented
quickstart commands or examples compile and that README routing points users to
the canonical suite.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT widen into benchmark
classification, stability policy, or release automation beyond the bounded
quickstart scope.
