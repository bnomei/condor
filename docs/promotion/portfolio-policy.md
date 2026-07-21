# Portfolio Policy

`SolverPortfolio` remains a recommendation surface, not runtime dispatch.

## Recommendation update rules

1. A candidate may replace a canonical recommendation only after:
   - correctness + contract gates pass
   - declared workload improvement is reproduced on held-out evidence
   - specialist boundaries are documented if not general-purpose
2. Watch-only lanes may be listed publicly but are not default onboarding picks.
3. Specialist candidates may stay non-canonical even when they are useful.
4. Public docs should present canonical entrypoints first, candidate details in
   lane docs second.
