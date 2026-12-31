# Schedule couriers on a grid

[All guides](README.md) · [Spread orders without scheduling](reuse.md#spread-orders-across-crossings) · [Try a joint plan in Path Lab](labs.md#try-interchangeable-bays-in-path-lab)

When couriers share a map, individual paths can collide. For named orders
on 0.7.2, start with `MapfProblem` and `MapfStarterPlanner`. The planner
reserves cells in a fixed order through a deadline. It can miss a feasible
schedule. Call `MapfProblem::validate_plan` to check a `MapfPlan` for shared
cells and head-on swaps. See the [multi-agent API](../src/mapf.rs) for
`MapfConflict` and `MapfPlanMetrics`.

The four workflows below use `grid` from [the checkout](README.md#grid-workflows).
Run commands from the repository root. Each step or wait takes one tick.

- With named goals, [choose one spawn time](#choose-a-spawn-around-fixed-traffic) or [repair orders after a closure](#reroute-the-fewest-couriers).
- With interchangeable bays, [assign destinations](#assign-interchangeable-bays) for a distance bound or [adjust deadlines](#reschedule-bay-deadlines) for playable walks.

## Choose a spawn around fixed traffic

In the [van example](../examples/departure_windows.rs), a van crosses the top row
of `.../.#./...` from left to right and parks. A courier needs to go from the
top middle to the top left by tick 8. Spawn at 0 and the courier must go the
long way around, arriving at 7. At 1 the van occupies the start. **Spawn at
2 and arrive at 3.** The courier is absent before spawn, so it can miss the
van entirely.

With `grid` in this checkout, call
`let book = DepartureWindows::prepare(&grid, &fixed, start, goal, horizon)?;`.
Pass other couriers' `MapfAgentPath` tracks, or `&[]` for a quiet map. Only
positions matter. Each track starts at tick zero and holds its last cell
from first arrival through the inclusive horizon, even if the track ends
early. A cardinal step or wait takes one tick regardless of toll. Following
is legal, sharing a cell or swapping across an edge is not. Nobody changes
destinations. Keep `MapfStarterPlanner` for planning named orders from zero.

- `book.ranges()` yields sorted, disjoint `DepartureRange` values. For each
  `t` in `first..=last`, the earliest arrival is `floor.max(t + moves)`.
  The example gives `0..=0` and `2..=7`. Empty ranges rule out all spawns.
- `book.arrival(t)?` gives the earliest absolute tick without allocating.
  `book.path(t)?` gives one owned `Vec<Point>` from spawn through first
  arrival, including waits. Play index `i` at tick `t + i`, then hold the
  goal through the horizon. Ties may differ from the starter. Both calls
  return `None` for a gap, including when the courier cannot stay parked.
- `DepartureError::Invalid` means unusable endpoints, an empty or illegal
  track, or conflicting traffic. `Horizon` rejects horizons over 1,048,576,
  tracks longer than `horizon + 1` and queries past the horizon. `Budget`
  limits cells including walls, tracks, runs of one cell and retained routes
  to 262,144 each, and explicit positions and search work to 8,388,608 each.
  Fragmented traffic can exhaust the budget even on a small map. `Allocation`
  means storage was refused. No error returns a partial answer. Free memory
  and retry preparation or ask the same snapshot for the path again.

**Rebuild after editing the grid, tracks, trip or horizon.** Even if every
arrival stays the same, an old path may now collide with a van.

```sh
cargo run --locked --no-default-features --features grid --example departure_windows
```

## Reroute the fewest couriers

Only Zoe uses tile 4 in the [dispatch example](../examples/reroute_after_closure.rs),
but closing it before dispatch changes **all three orders**. Number two open
rows `0123` and `4567`. Each digit below is a position at tick 0, 1 or 2.

| Courier | Issued | Close 4 | Why the order changes |
| --- | --- | --- | --- |
| Zoe | `045` | `015` | The only detour that meets tick 2 uses tile 1. |
| Ari | `211` | `221` | Zoe needs 1 at tick 1, so Ari waits on 2. |
| Kai | `322` | `332` | Ari still occupies 2, so Kai waits on 3. |

With `grid` in this checkout, call
`condor::reroute_after_closure(&problem, &issued, horizon, closed)`.
Pass the **original** `MapfProblem` and `MapfPlan` for each independent
closure. The `Point` must be open and cannot be anyone's start or goal.
It stays closed from tick zero through `horizon`, inclusive.

- `Ok(Some(repair))` gives a `Reroute`. Notify `repair.changed_ids` in
  problem order. Each name counts once if any position differs, including
  implicit goal waits. The minimum ignores tolls, arrival times, the number
  of differing positions and `MapfObjective`. Ties can go either way.
- Play `repair.plan.agent_paths[i].positions[t]` for all couriers together.
  Rows follow problem order and include every tick through the deadline.
  Closing 7 instead returns the same moves with an empty notification list.
- `Ok(None)` proves no schedule meets this deadline. A solo trip `012` with
  tile 1 closed needs four ticks instead of two. A failed starter plan or
  an error from this call gives no such proof.

`RerouteError::Invalid` rejects a bad closure or issue, even for a tile
nobody uses. Give each agent a distinct ID and one track in any order, from
its start to its named goal in at most `horizon + 1` positions. Move one
open tile horizontally or vertically, or wait. Following is legal; sharing
and swapping are not. Stay parked from first arrival, even at tick zero.

Size checks come first: at most 64 agents, horizon 256 and 1,048,576
cell-time slots (all cells including walls times `horizon + 1`). Search can
grow exponentially. `Limit` covers size and search caps: 16,384 conflict
nodes removed from the queue, 64 constraints along a branch and 268,435,456
cumulative cell-time slots across individual route searches. These are not
time limits. `Allocation` means storage was refused. Neither returns partial
orders or alters the inputs. Freeing memory can help after `Allocation`.
Even two couriers on six cells can exhaust the search. Run this outside the
frame loop. If any valid plan will do, try `MapfStarterPlanner` on the edited
grid instead.

In Condor Lab, open **Consumer Surfaces → reroute_after_closure** for the
example and comparison commands. In [Path Lab](labs.md#try-a-closure-in-path-lab),
change the deadline to see the difference between a refusal and an impossible
repair.

```sh
cargo run --locked --no-default-features --features grid --example reroute_after_closure
```

## Assign interchangeable bays

If each courier has a **named destination**, keep that order and use
`MapfStarterPlanner` directly. In a [two-cell aisle](../examples/mapf_target_assignment.rs)
two couriers cannot swap without a collision. If dispatch explicitly allows
either bay, both can stay put. The example builds a separate order and checks
the starter's plan against it.

With `grid` in this checkout, call `MapfTargetAssignment.assign(&grid, &starts, &goals)?`.
`TargetAssignment::goal_of[i]` indexes the goal for start `i`. Starts may
repeat, extra goals can go unused, and two entries at one cell are distinct
choices even though two couriers cannot park there together. `total_distance`
minimizes the sum of four-way hops, ignoring prices. This lower bound gives
no walks. Ties need not preserve the original pairing, minimize arrival times
or makespan, or let a planner succeed.

For example, on an open 3×2 grid, send `(0,0)` to `(0,1)` and `(2,0)` to
`(0,0)`. The named trips take one and two ticks. Swapping goals also costs
three hops, but now one courier needs all three ticks. If the shift ends at
tick two, the original order wins.

`TargetAssignmentError` reports too few goals before checking walkability
(starts first, then all goals). No starts gives an empty assignment after
validation. Otherwise, `Limit` rejects more than 16,777,216 grid cells or
start × goal pairs, or a minimum total above `usize::MAX`. `Infeasible`
means no complete reachable matching.

Set a smaller goal limit to fit your memory budget. The dense matrix alone
can take 128 MiB, and the search also reserves space per goal. On a two-cell
grid with one start and 16,777,216 goal entries, the call requested about
784 MiB on 64-bit Linux and 592 MiB on 32-bit Linux, excluding the inputs.

## Reschedule bay deadlines

Use `let shift = BayDelays::prepare(&grid, &starts, &bays, horizon)?;`
independently. It borrows the grid and both slices, and considers **all**
pairings at `shift.minimum_moves()`.
Call `shift.rescue(&due)?` with one inclusive deadline per bay in input order.
Only the final occupant must park by the date. Earlier visitors can leave.
A one-tick delay lets the occupant park on the next tick, never past the
horizon. Dates at or beyond the horizon, including `usize::MAX`, cost nothing.

`Some(BayRescue)` minimizes the number of delayed bays at that movement
bound. `delayed` lists zero-based bay indices in ascending order. `moves`
excludes waits. `plan.agent_paths` follows start order, labeled `"0"`, `"1"`,
and so on, with every tick from zero through the horizon. Tied plans and
delay sets may differ. `None` rules out a rescue under these restrictions
only. A longer route, later horizon or extra postponement is a different problem.

`BayDelayError::Invalid` covers unequal lengths, unusable cells, duplicates
within either set or a wrong date count. A start may also be a bay.
`Limit` declines more than 256 couriers or a `grid.cell_count() * (horizon + 1)`
above 131,072 (including walls and tick zero). `Unbalanced` means some connected component
has unequal counts. Retry on the same shift after any date edit or error;
prepare again if the grid, endpoints or horizon change.

In the [waiting example](../examples/bay_delays.rs), three hops suffice but the
east bay cannot fill before tick two. With synthetic dates `[east, center]`
of `[1, 1]`, delay east. `[0, 1]` is impossible and `[2, 1]` needs no delay.

```sh
cargo run --locked --no-default-features --features grid --example mapf_target_assignment
cargo run --locked --no-default-features --features grid --example bay_delays
```
