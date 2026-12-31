# Preview route edits and closures

[All guides](README.md) · [Compare routes](routes.md) · [Try edits in Path Lab](labs.md#try-grid-previews-in-path-lab)

For a single proposal, edit a copy of the grid and run `AStar`. For repeated
decisions, use the `grid` feature from [the checkout](README.md#grid-workflows).
These workflows are absent from 0.7.2. Run examples from the repository root.

| What are you changing? | Start here |
| --- | --- |
| One booked walk into another | [Check intermediate steps](#pause-bookings-during-a-route-edit) |
| Gates that might fail | [Choose two backup routes](#print-two-backup-routes) or [find critical gates](#plan-door-repairs) |
| Gate states, road prices or walls | [Preview the walk](#preview-one-trip-in-a-game-editor) or [inspect A* visits](#inspect-the-expansion-order-after-door-edits) |
| A player's choice or a depot toll | [Preserve the choice or check a price range](#keep-player-choices-or-check-a-toll) |

## Pause bookings during a route edit

In the [market](../examples/route_clearance.rs), number the stalls by row:
`012 / 345 / 678`. A courier wants to change `DDRR` to `RRDD`. **Both walks
are clear, yet tickets 10, 20 and 30 must pause for four edits.** The first
edit alone sends the courier through the center at tick two.

| Ticket | What it forbids the courier to do | Action |
| --- | --- | --- |
| 10 | Leave 3 for 4 at tick 1 or 4 for 7 at tick 2 | Pause |
| 20 | Leave 1 for 4 at tick 1 or 4 for 5 at tick 2 | Pause |
| 30 | Occupy 4 at tick 2, booked twice | Pause once |
| 40 | Leave 4 for 3 at tick 1 or occupy 4 at tick 5 | Leave active |

`RouteEdit::prepare(&grid, &original, &replacement, limits)?` borrows two
nonempty slices of `Point` on a fixed positive-cost four-way grid. Neither
walk needs to be cheapest. Each edit swaps two consecutive perpendicular
steps. The opposite corner must be open, unused on the current walk and
priced like the corner it replaces. A walk cannot wait or revisit a cell.

Each `Booking { ticket, tick, block }` names an ID and a **walk index**,
starting at zero. `BookingBlock::Cell(p)` forbids occupancy at that tick.
`BookingBlock::Step(p, q)` forbids departure from `p` to `q` then. To block
a head-on swap, reverse the other actor's step. Book its cells separately.
The courier parks at the goal forever. To model another actor holding a
cell, book each tick from the hold through arrival under one ID, or just
the first held tick if it starts later.

Call `pair.clearance(&bookings)?` with a fresh complete batch. In the returned
`Clearance`, `original` and `replacement` list all ticket IDs hit on each walk. An ID can appear
in both. `required` includes both sets and all unavoidable intermediate
hits. Each list is sorted and unique. Every script needs those pauses,
and they suffice for **every shortest script**. Longer scripts can hit
more tickets. Condor checks discrete walks, not animation or live traffic.

`edits` gives the minimum count. For playback, obtain `pair.script()?`
before pausing anything. Pause every record under each required ID. On a
copy of the original, replace the cell at each returned index with the
other common neighbor of its two flanks. One order is `2, 3, 1, 2`:
`DDRR → DRDR → DRRD → RDRD → RRDD`. Restore the tickets you paused except
those in `replacement`. Here you can restore all three. If bookings change,
query again. If either walk or the grid changes, prepare again.

`RouteEditLimits { ranks: 5, edits: 4, bookings: 8 }` fits this example
exactly. The inclusive limits count cells per walk including the start,
edits even without playback, and records per batch including duplicates.
They do not bound bytes or elapsed time. Preparation uses linear space in
walk length but can take quadratic time. Queries store hits before removing
duplicates. Playback needs linear scratch plus one `usize` per edit.

`RouteEditError::InvalidRoute` and `InvalidBooking` mean bad input. Only
`DifferentClass` proves that no edits can connect the walks, even without
bookings. `Limit` can precede validation or that proof. Prepare again with
larger limits if affordable. `DistanceOverflow` means the edit count bound
exceeds `usize::MAX`. `Capacity` means storage could not be reserved, even
for a script whose count fits. No error gives a partial answer. After a
failed query or playback, retry on the same pair when resources allow.

```sh
cargo run --locked --no-default-features --features grid --example route_clearance
```

## Print two backup routes

In the [courier yard](../examples/backup_routes.rs) `7A5/4A2`, each `A` is an
open gate priced at 1. From top left to bottom right, `RDR` costs 4 but
uses both gates. Fixing that route first leaves no backup. Print `DRR` for
7 and `RRD` for 8 instead. The **minimum combined fare is 15**. If the north
gate jams, play `DRR` without searching again.

`BackupRoutes::find(&grid, start, goal, &doors)?` returns two owned four-way
walks in `routes`, their matching `fares` and the `total`. Both fares and
the sum are `u128`. Each walk pays for every entry after its free start.
Only listed doors are exclusive. Shared floor is charged twice, and both
walks can be identical if they avoid the doors. Staying put costs zero twice.
`Ok(None)` proves that no pair works, even if a single route exists.

As with `DoorCuts`, pass a slice of distinct open points off both endpoints.
An empty list is fine. `BackupRoutesError::Endpoint` checks start then goal.
The first bad zero-based offset gives `InvalidDoor` (outside), `EndpointDoor`,
`UnavailableDoor` (blocked) or `DuplicateDoor`. `Capacity` reports a failed
reservation, including for the door marks before validating the list.

`YenKShortest` can return two routes sharing a gate. `DoorCuts` tells you
which closures raise the cheapest price. Neither plans the two cards together.
The pair has no promised order, tie choice, collision
avoidance or protection against two failures. Recompute for a changed map,
trip or door list. To minimize bends on one affordable walk instead, use
[`TurnBudget`](routes.md#spend-fewer-turns).

If each ticket has its own wallet, use
`BackupRoutes::find_capped(&grid, start, goal, &doors, ceiling, node_limit)?`.
It minimizes the total among pairs where **both fares are at most `ceiling`**
(`u128`). Zero buys only a stationary trip. On the Ferry map `1866/8112/3591`,
travel from cell 0 to 11 with doors 4, 5, 6, 7, 8 and 10 (row-major from zero).
At 24, rejecting the uncapped pair misses a solution. Choosing the pair with
the lowest worst fare costs one coin extra.

| Ceiling per ticket | Fares | Minimum total |
| ---: | ---: | ---: |
| 22 | No pair | |
| 23 | 20 + 23 | 43 |
| 24 | 18 + 24 | 42 |
| 26 | 13 + 26 | 39 |

Set `node_limit` (`usize`) to bound the work. Each node runs up to two
shortest-path searches with different doors forbidden. The root counts even
when staying put. With `k` doors the search can take `2^k` nodes and uses
space linear in the grid size. After validation, zero nodes or exhaustion
before proof returns `BackupRoutesError::NodeLimit`, even if the search found
a playable pair. Retry from scratch with a larger allowance. Only `Ok(None)`
rules out an affordable pair. Use `find` when there is no ceiling.

```sh
cargo run --locked --no-default-features --features grid --example backup_routes -- south
cargo run --locked --no-default-features --features grid --example backup_routes -- ferry
```

## Plan door repairs

Use `DoorCuts` to find single gates and pairs whose closure eliminates all
cheapest routes. Trips move in four directions and pay for entering each
cell after the free start. Rerun after edits or endpoint changes.

```rust
use condor::{DoorCuts, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let town = condor::grid!["...", ".5.", "..."]?;
    let (start, goal) = (Point::new(0, 1), Point::new(2, 1));
    let doors = [Point::new(1, 2), Point::new(1, 0)];
    let cuts = DoorCuts::find(&town, start, goal, &doors, 1)?.unwrap();
    assert_eq!(cuts.price, 4);
    assert!(cuts.singles.is_empty());
    assert_eq!(cuts.pairs, [[0, 1]]);
    Ok(())
}
```

The courier can take either street for 4 coins.
Closing both gates forces a 6-coin crossing.
[Try Door Pairs in Path Lab](labs.md#try-grid-previews-in-path-lab).

For [door repairs](../examples/door_cuts.rs), `DoorCuts::find` considers every
cheapest route. Each reported closure independently raises the original
`u128` price or disconnects the trip. It gives no replacement price.
`Ok(None)` means the original trip was disconnected. Empty lists in `Some`
mean the trip exists but no listed single or pair destroys that price.

Supply distinct open cells other than the endpoints. Keep their order:
`singles` lists zero-based offsets in increasing order. Each pair `[i, j]`
has `i < j` and neither member suffices alone. The pairs follow sweep order,
not sorted order. Recompute if the list changes. `DoorCutsError` distinguishes
bad endpoints, the first invalid or duplicate door offset, `PairLimit` and
`Capacity`. The last argument caps pair count only. Even zero allows singles,
but one excess pair refuses the entire answer. There is no time or memory cap.

```sh
cargo run --locked --no-default-features --features grid --example door_cuts
```

## Preview one trip in a game editor

`DoorAtlas` and `EditBand` take time and memory to prepare, so reuse
the same instance across proposals and include setup when comparing with
a fresh search.

Start with `AStar` for a single edit or frequent rebuilds. Try `DoorAtlas`
when testing many distinct combinations of gates or tolls. If the same few
combinations recur, caching their routes may be cheaper. Try `EditBand` for
repeated short edits such as painting a road. Long strokes and openings into
large disconnected areas can cost more than a fresh search.

Use `condor::{DoorAtlas, EditBand}` with the existing `grid` feature to ask
“what if?” without committing an edit. Both fix the start and goal, move in
four directions, and charge for entering each cell after the free start.
Each call stands alone. Neither accepts a budget nor reports visits.

| | `DoorAtlas` | `EditBand` |
| --- | --- | --- |
| Prepare | `DoorAtlas::new(&grid, start, goal, &doors)` owns a snapshot. Rebuild for other cells, endpoints or a different door list. | `EditBand::new(&grid, start, goal)` borrows the base. Drop it before changing the base. |
| Preview | `atlas.query(&states)` takes one state per door in the original order, even for initially blocked doors. | `band.preview(&writes)` takes absolute `(Point, state)` writes. Last write wins per cell. Omitted cells keep their base state. |
| Found | An owned `Path` with exactly the steps and `usize` cost of unlimited `AStar`, even on ties. | An `EditBandRoute`: `(u128, Vec<Point>)` with any cheapest route and its full price, even above `usize::MAX`. |
| `Ok(None)` | Disconnected or no route fits `usize`. | Disconnected only. |

A state is `None` to close or `Some(NonZeroUsize)` to open, reopen or reprice.
Both constructors check the start, then the goal, for bounds and walkability.
`DoorAtlasError` distinguishes invalid endpoints, the first out-of-bounds,
repeated or endpoint door, and a wrong state count. `EditBand::new` returns
`GridSearchError` for invalid endpoints. On preview, `EditBandError` reports
the first out-of-bounds write before checking for a final closure of the
start, then the goal. A rejected preview leaves the next one unaffected.

Try the [courtyard editor](../examples/route_previews.rs) from this checkout:

```sh
cargo run --locked --no-default-features --features grid --example route_previews
```

## Inspect the expansion order after door edits

Use `condor::DoorVisits` from this checkout with `grid` when the **search
order** matters. Two gate settings can yield the same walk and fare, yet
only one reaches the goal within five expansions. For unlimited walks alone,
consider `DoorAtlas`. For short sessions or small caps, compare with fresh
`AStar` before paying for the index. Cache answers if only a few states recur.
The session retains the grid and an index that can hold several entries per
cell. Check peak memory during preparation as well as memory between edits.

`DoorVisits::new(grid, start, goal, &doors)?` takes ownership of the map.
Fix two open endpoints and one to eight distinct in-bounds doors away from
them. Doors can start closed. `session.edit(&states)?` sets every door in
the original order: `None` closes it and `Some(NonZeroUsize)` opens or
reprices it. `DoorVisitsError` distinguishes invalid endpoints, an invalid
door count or location, and a wrong edit length. A rejected edit changes
nothing. Rebuild for other cells, endpoints or a new door list.

`session.quote()` returns an optional `DoorVisitQuote` that borrows the
edited map. Handle both outcomes:

- `None`: the index cannot guarantee an answer at these prices. **Run `AStar` on
  `session.grid()` with the same trip and cap.** A route can still exist.
- `Some(quote)`: `quote.cost()` gives the unlimited price or `None` for
  disconnection. `quote.visits()` counts live expansions, including the goal
  if reached. `quote.select(5)` gives the fifth `Point` expanded, which can
  be off the route. Rank zero and ranks beyond the count give `None`.

Use `quote.exhausted(5)` to check the cap without building a walk.
`quote.result(Some(5))` gives the exact capped A* walk and price, a miss,
or `GridSearchError::BudgetExhausted`. The goal wins at the limit. A
disconnected search that hits the limit exhausts its budget. A zero cap
still permits the first visit. An indexed grid can reject a disconnected
trip with zero visits. Use `result(None)` for unlimited search.

The [dispatch example](../examples/door_visits.rs) runs a real capped fallback.
Expansion counts do not predict elapsed time.

## Keep player choices or check a toll

These **checkout-only** APIs use `condor` with `grid` alone. Each borrows the
map, moves in four directions and charges on entry after a free start. Rebuild
after every committed edit, including undo. Returned paths are yours to keep.
Neither accepts a budget or reports visits. Invalid trip endpoints return
`GridSearchError`, and a price of exactly `usize::MAX` is valid.

- [Player choices](../examples/route_pins.rs): use `RoutePin::pick` on a correctly
  priced, simple displayed walk at a blocked `RoutePost`. A pin remembers how
  the walk passes the post, not its exact steps. The game owns map-local keys
  and must change the generation whenever a post moves or is replaced, even
  if it returns. `RoutePins::new(&grid, start, goal)?.query(&pins, live)`
  asks for a cheapest walk keeping every choice. Resolve each key to the
  current post, or `None` for a missing or ambiguous key. `RoutePinError`
  separates a different trip (including reversal), lost post, disconnection,
  price overflow, one unaffordable choice and two conflicting choices. The
  caller decides which choices to relax. No pin permits a premium detour. A
  pin is an in-memory choice, not a save format. If you cannot establish the
  post’s identity after loading, ask the player to pick again.
- [Toll changes](../examples/toll_windows.rs): `TollWindows::new(&grid, goal)?`
  prepares all starts. Select an open cell with `slider(cell)` and try one
  absolute `NonZeroUsize` entry price at a time. Within `TollSlider::prices`,
  including both endpoints, `preview` preserves unlimited `AStar` steps or
  absence for every start. `TollPreview::price` and `query` use the new cost.
  `Ok(None)` means disconnected or too expensive for `usize`.
  Outside the window, `Err(start)` identifies one affected start. Search the
  proposed map for a replacement order. **Recheck saved choices even inside
  the window.** Two routes around a tower can both cost 4. Raising the south
  toll can leave every A* route unchanged while the player's southern choice
  now costs 5. Rebuild and recheck the player's choices after commit or undo.

Reuse the preparation across choices or proposals. For a small menu of known
alternatives, compare against checking those walks directly. If you only need
to reissue a few orders, search those trips instead of preparing all starts.
See [running the examples](../examples/README.md#running-examples).
