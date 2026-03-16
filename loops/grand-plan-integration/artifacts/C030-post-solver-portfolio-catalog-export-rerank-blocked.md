# grand-plan-integration C030 -- post-solver-portfolio-catalog-export rerank

Status: `blocked`

Baseline reviewed:
- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`
- `tra-star-waypoint-database-policy-profile-v1`
- the current grand-plan, spec, and loop handoff surfaces

Comparison outcome:
- ecosystem/productization has now landed a recommendation facade, a canonical
  integration guide, a shared reusable catalog surface, and a canonical
  machine-readable export surface
- practical-navmesh remains narrowed only to broader post-policy-profile
  families
- replanning remains narrowed only to broader post-helper rebundling families

Decision:
- emit no new spec
- keep `grand-plan-integration` parked

Narrowest real next decision:
- choose which surviving branch should narrow next below family level:
  `practical-navmesh`, `replanning`, or broader `ecosystem/productization`
