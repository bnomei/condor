# C013 Next Grid Candidate Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C013`.

## Hypothesis

After `C012`, the highest-leverage next algorithm packet is the specialized
uniform-cost grid candidate that adds the most new signal without simply
recombining the heuristic and bidirectional behaviors already measured in the
current portfolio.

## Validation

- repo-local program documents reviewed
- current bakeoff loop artifacts reviewed
- canonical BFS vs A* comparison reviewed
- canonical A* vs bidirectional-BFS comparison reviewed
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Candidate Comparison

### Jump Point Search

- Explicitly named in the program-level candidate families for
  uniform-cost grids.
- Aligned with the current frozen problem contract:
  - 4-way movement
  - uniform-cost maps
  - static obstacles
- Produces new information about whether grid-specific pruning can preserve the
  kept A* wins without relying on the same frontier behavior or plain
  bidirectional expansion already explored.

### Bidirectional A*

- Not named anywhere in the current repo-local program documents or ideation
  notes.
- Recombines two signals the repo already has:
  - heuristic search through `AStar`
  - bidirectional expansion through `BidirectionalBfs`
- Lower information gain after `C011` and `C012`, because the current open
  issue is still heuristic misalignment on rooms and plain bidirectional search
  already failed to displace either kept baseline there.

## Decision

- Keep the candidate-selection cycle.
- Emit `jump-point-search-v0` as the next bounded algorithm packet.
- Do not emit `bidirectional-a-star-v0` from the current evidence base.

## Why This Is The Stronger Packet

- `Jump Point Search` is the only candidate of the two that is already present
  in the repo-local algorithm roadmap.
- It is specialized for the exact problem family the repo is freezing today:
  uniform-cost grids.
- It adds a new search-shape hypothesis instead of mostly recombining already
  measured heuristics and frontier directionality.
