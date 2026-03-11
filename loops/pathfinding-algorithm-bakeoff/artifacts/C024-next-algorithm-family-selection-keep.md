# C024 Next Algorithm Family Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C024`.

## Hypothesis

After `C023`, the highest-leverage next bounded packet is no longer a smaller
`RectangularSymmetryReduction` micro-optimization. The strongest next move is
the algorithm family that adds the most new signal against the current
portfolio without requiring preprocessing-heavy map infrastructure or simply
recombining already-measured behavior.

## Validation

- repo-local program documents reviewed
- current bakeoff ledger and handoff reviewed
- current shared benchmark artifacts reviewed
- primary-source algorithm references reviewed:
  - `https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-aaai11.pdf`
  - `https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-icaps14.pdf`
  - `https://webdocs.cs.ualberta.ca/~jonathan/publications/ai_publications/portals.pdf`
- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Candidate Comparison

### Jump Point Search, narrowed to cardinal pruning

- Highest information gain against the current portfolio:
  - `AStar` still owns `4/5` shared-wave slices
  - `RectangularSymmetryReduction` now covers rooms/chokepoint/comb specialist
    behavior
- Strongest fit among the non-preprocessing families:
  - uniform-cost grids
  - online pruning
  - no extra memory or preprocessing in the primary-source formulation
- Already has repo-local design trail:
  - `C013` originally emitted `jump-point-search-v0`
  - `C014` deferred it only because a broad direct 4-way implementation was too
    risky at that moment
  - the old spec already contained an escape hatch to narrow the packet to a
    corridor-skipping/cardinal-pruning form

### Portal-based true-distance heuristics

- Primary sources show strong performance potential, but the family depends on:
  - map partitioning
  - portal extraction
  - stored inter-portal distances
- That is a poor fit for the current repo contract:
  - one-shot benchmark requests
  - no preprocessing API
  - recent evidence that room-side materialization can overpay badly
- Better treated as a later lane once the project explicitly supports
  preprocessed map models.

### Bidirectional heuristic search

- Still plausible long-term, but lower information gain today:
  - the repo already measures heuristic search through `AStar`
  - the repo already measures directionality through `BidirectionalBfs`
- The main current open question is still whether a grid-specialized pruning
  family can challenge `AStar` on the dense and structured slices without
  preprocessing. A bidirectional heuristic packet would mostly recombine
  signals already present.

## Decision

- Keep the selection cycle.
- Emit `jump-point-search-cardinal-pruning-v0` as the preferred next bounded
  algorithm packet for the current 4-way contract.
- Keep `jump-point-search-v0` only as the broader ancestor spec and do not use
  it as the next implementation target.
- Do not emit a portal-heuristics or bidirectional-heuristic-search packet from
  the current evidence base.

## Why This Is The Stronger Packet

- It adds the most new signal without demanding a new preprocessing API.
- It reuses an already-emitted family from the repo roadmap instead of
  inventing a fresh branch with weaker local evidence.
- It narrows the earlier JPS ambition to the part that best matches the current
  4-way contract: cardinal pruning and corridor skipping with exact path
  reconstruction.
