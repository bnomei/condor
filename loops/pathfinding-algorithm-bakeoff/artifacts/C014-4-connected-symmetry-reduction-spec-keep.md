# C014 4-Connected Symmetry Reduction Spec Keep

Captured for `pathfinding-algorithm-bakeoff/C014`.

## Hypothesis

If the current open loss is a rooms-and-corridors case on a 4-way uniform-cost
grid, then the next specialized packet should favor a 4-connected
symmetry-reduction family over a direct Jump Point Search implementation that
fits more naturally with diagonal or 8-neighbor formulations.

## Validation

- repo-local program documents reviewed
- current bakeoff loop artifacts reviewed
- primary-source algorithm references reviewed:
  - `https://users.cecs.anu.edu.au/~dharabor/pathfinding.html`
  - `https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-aaai11.pdf`
  - `https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-botea-kilby-sara11.pdf`
- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Candidate Comparison

### Jump Point Search

- Still belongs in the repo's algorithm design space for uniform-cost grids.
- Higher implementation risk on the current contract:
  - the repo is 4-way only
  - exact cardinal path reconstruction is mandatory
  - the primary-source formulation is not a clean drop-in for the current
    movement model

### Rectangular Symmetry Reduction

- Primary-source fit is stronger for the current repo:
  - 4-connected grids
  - rooms and corridors
  - optimal path preservation
- More directly aligned with the current open failure mode:
  - the rooms slice remains the lone `AStar` runtime loss
  - the repo still uses a 4-way uniform-cost contract

## Decision

- Keep the refinement cycle.
- Emit `rectangular-symmetry-reduction-v0` as the preferred next bounded packet
  for the current 4-way contract.
- Keep `jump-point-search-v0` emitted but defer implementation until a cleaner
  4-way adaptation path or an 8-way movement packet exists.
