# Try Condor in the terminal

[All guides](README.md) · [Grid workflows](README.md#grid-workflows) · [Benchmarks](benchmarks.md)

Use **Condor Lab** to look up a solver. Use **Path Lab** to run it on an LDtk
level, preview an edit or play a route. Both [tools](https://github.com/bnomei/condor/tree/main/tools)
require a repository checkout. Start in its root with Rust and Cargo installed. The interactive
Path Lab shortcuts also use [`just`](../Justfile).

| To try… | Open |
| --- | --- |
| The solver catalog, example commands and coverage | [Condor Lab](#browse-the-catalog-in-condor-lab) |
| Gate changes, prices or alternate walks | [Grid previews](#try-grid-previews-in-path-lab) |
| Orders to a common destination | [Shared goals](#compare-orders-to-a-depot) |
| A run without opening the editor | [JSON profiles](#run-grid-previews-as-json) |
| Multiple couriers | [Interchangeable bays](#try-interchangeable-bays-in-path-lab), [departure times](#try-departure-times-in-path-lab) or [a closure](#try-a-closure-in-path-lab) |
| An existing route with optional stops | [Waypoint shortcuts](#try-waypoint-shortcuts-in-path-lab) |

## Browse the catalog in Condor Lab

Open **Consumer Surfaces** for the grid editor examples and their limits.
They leave the recommendations in **Solver Picks** unchanged.
For example, select **RouteEdit** to find the command that plays the
[market edit](edits.md#pause-bookings-during-a-route-edit).

Run the full-screen catalog:

```sh
cargo run -p condor-lab --bin condor-lab
```

Run the deterministic noninteractive summary:

```sh
cargo run -p condor-lab --bin condor-lab -- --summary
```

Run help:

```sh
cargo run -p condor-lab --bin condor-lab -- --help
```

The catalog is read-only. Look for `covered`,
`capture-only` or `gap` for benchmark coverage, and `stable`, `watch-only`
or `supporting` for API status. You can inspect reports, capture commands
and atlas sources here. Run benchmarks separately.

## Replay the README map

1. Run `just open-path-lab-corpus grid` from the repository root.
2. Press `L`, then `/`, type `rooms-84x60-p12` and press Enter twice.
3. Press `r` to run A*. You should see `AllFound` for 24 agents. Each route
   is independent, so agents can share a tile at the same time.
4. Press Space to play or pause. Press `J` three times from the start to
   reach turn 105 of 353, as in the [README](../README.md).

## Try grid previews in Path Lab

1. Run `just open-path-lab-corpus grid`.
2. Press `L`, then `/`, type `tiny-atlas-1` and press Enter twice. The trip
   runs from `(0,0)` to `(3,3)` around a blocked post at `(1,1)`. Coordinates
   start at the top left.
3. Press `P`, type `count` and press Enter. You should see eight cheapest
   walks at cost 6. Press `P` again to try another proposal below. Previews
   leave the level unchanged.

| Proposal | What to look for |
| --- | --- |
| `yen 10` | Eight patrols cost 6. The ninth and tenth cost 8. Use `<` and `>` to change rank and Space to play the selected route. |
| `count` | Eight walks tie at cost 6. Counting takes 15 visits and creates no playback. |
| `walks 3` | Play `EEESSS`, `EESESS` and `EESSES`. Try `walks 10` to see all eight without the two pricier patrols. |
| `fares 8` | Exactly eight routes cost 6, none cost 7 and more than eight cost 8. Use `<` and `>` to inspect each price. |
| `classes 0` | Those eight cheapest patrols form two groups. Play `SSSEEE`, then press `>` to try `EESSSE` at the same price. |
| `clearance SSSEEE SSEEES 9@3:1,2S` | Both walks are clear. Press `>` once: the courier now steps south from `(1,2)` at tick 3. Pause ticket 9 for the three edits. |
| `detours 9` | The last of ten simple eight-step walks is `SSSENESE`. Press `>` to wrap to rank zero. |
| `detours SSEENESS 6` | The walk has rank 5. Change the cap to 5 to see a valid walk outside the menu. Change its last step to `N` to see an invalid walk. |
| `turns 6` | Six coins buy a walk with one bend. Try `turns 5` to see the minimum fare without a playable route. |
| `backups 1,0 0,1` | Two routes cost 6 each and leave by different gates. Press `>` to switch routes and rewind. |
| `backups cap 6 4 1,0 0,1` | Both fares fit. Lower the fare ceiling to 5 to rule out a pair, or keep it at 6 and lower the node limit to 1 to see a refusal. |
| `cuts 4 1,0 0,1 2,0 0,2` | Four different pairs cut off the goal. Use `<` and `>` to inspect the marked cells. Try a limit of 3 to see the whole report refused. |
| `doors 1,0=x 0,1=3` | Close the east gate and charge 3 at the south gate. The trip costs 8. |
| `band 1,0=x 0,1=x 0,1=3` | Close both exits, then reopen the south exit in the same stroke. The last write wins. |
| `pins 1,1=SSSEEE` | Choose the south side with a walk from the Agent to its Goal. A route on that side costs 6. |
| `toll 0,1=2` | All A* orders stay valid. If you apply this price, the southern choice is no longer cheapest. |
| `toll 1,0=2` | The price lies outside the safe range. Replan from `(0,0)` instead of playing a stale route. |
| `visits 2 2,0=x 0,1=1` | A* expands `(1,0)` second. The `V` marker lies off the returned walk `SSEEES`. |

### Inspect expansion order with a budget

To try an expansion cap, enter `:set budget 7`, then press `P` and enter
`visits 4 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1`. The final trip succeeds in
seven visits. Press `<` for a disconnected trip, then `<` again for a trip
that needs eight visits. The marker shows the requested **uncapped** rank,
even past the cap. Repeat the same one to eight gates in order in each batch.
If no quote is available, Path Lab runs A* with the same budget and no marker. Enter
`:set budget off` before trying other previews.

### Compare ranks, fares and bookings

Path Lab accepts `yen 1` through `yen 16` on grids of at most 16,384 cells.
All ranks share 8,388,608 visits. Exhaustion refuses the entire preview;
try fewer paths. If fewer routes exist, you can play the ones found.
Changing rank pauses playback and rewinds to the start. Press Space on
the Canvas or Timeline to play or pause. These limits apply only to Path Lab.

For `count` and `walks`, select one Agent on a grid of at most 16,384 cells.
Ask for 1–16 walks. A full list may leave out ties. Run `count` on the same
trip to check. On `tiny-atlas-1`, `:set budget 14` stops either query without
a partial result. `:set budget 15` lets both finish. Reset with `:set budget off`.

On `weighted-detour-7x3`, `fares 4` shows `2 0 0 0 0 0 4 0 >4` for prices
8 through 16. Try `fares 10` to see all ten routes counted at 16. With
`fares 0`, `>0` means available and `0` means impossible. There is no playback.
Select one Agent with cell endpoints on a non-joint grid of at most 16,384
cells. Path Lab allows 4 MiB of scratch and 4,194,304 work units per call.
Large open maps can hit the [work limit](routes.md#count-routes-by-exact-fare) at
any cap. Rerun after editing or undoing a change.

Unlike Yen, `classes` and `detours` start at rank **zero**. Select one Agent
on a grid of at most 16,384 cells. `classes` groups equal-toll corner swaps.
`detours` requires unit costs. Its optional last number limits the menu to
that many choices. Use `<` and `>` to rebuild the next choice and Space to
play it. After an edit, check the walk again because its rank can change.

For `clearance OLD NEW [ID@T:X,Y[DIR] ...]`, write two simple `NESW` walks
from one Agent to its Goal (`-` for a stationary trip). Each ticket forbids
the cell at tick `T` or, with a direction, the step leaving it then. Use
unsigned decimal numbers. Press `<` or `>` to undo or apply one corner edit,
Space to play the current walk, and `,` or `.` to browse IDs on narrow screens.
Try `clearance SSSEEE EESSSE`: the blocked post separates the two classes.
Path Lab allows 16,384 cells, 256 moves per walk, 64 records including repeats,
1,024 edits and 8,192 input bytes. Turn off the expansion budget first.

### Limit turns, protect a route or close a gate

On `weighted-detour-7x3`, try `turns 10`. The cart spends 8 coins and bends
twice. Press `>` to inspect the next threshold without changing the wallet.
Enter `turns 36` to play the straight route. An optional second number sets
the label limit (0–262,144, default 262,144). `turns 10 0` refuses to build
the menu, which differs from having too few coins.

For `backups`, mark up to 32 distinct open cells other than the endpoints.
Each mark shows which route uses it: `1`, `2` or `–` for neither. If one
marked door jams, play the route that avoids it. With no marks, the two
routes may be identical. Both `turns` and `backups` require one Agent on a
grid of at most 16,384 cells. Rerun after editing the map.

Use `backups cap CEILING NODES [x,y ...]` to limit each fare. Give the
search 0–256 nodes, including the root. Turn off `--budget` first. In the
`weighted-comb-trap-20x10` example below, 75 per route buys no pair. At 76
the two cards cost 74 and 76. Raising the ceiling to 81 **lowers the total
from 150 to 134** because fares of 53 and 81 now fit. An uncapped pair can
reach the same total with fares of 37 and 97, leaving one card over budget.

To see why losing a price differs from losing a route, switch to
`weighted-gap-wall-9x9` and try `cuts 0 1,4 4,4`. Closing `(1,4)` raises the
price from 16 to 18. Closing `(4,4)` disconnects the trip. The zero caps
pairs only. Path Lab uses Edit Band to price each closure independently.
For `cuts`, give a pair limit of 0–32 followed by 1–32 distinct open cells
other than the endpoints. Path Lab limits this preview to 16,384 grid cells.

Use `A` to select one Agent on a multi-trip grid. Give each pin a blocked
cell and a simple walk in `N`, `E`, `S`, `W` steps. Separate multiple picks
with spaces. After editing or undoing, use `:preview pins` to recheck them.
Replacing a post requires a new pick. `:preview clear` forgets the preview
and pins. Press `r` to run the ordinary solver.

## Compare orders to a depot

Run `just open-path-lab-corpus grid` and select `weighted-bands-48` with `L`.
Press `A`, then `/`, type `a2f6e758` and press Enter twice. Path Lab groups
Agents in the current case by goal **cell**, even if they reference different
Goal entities.

1. Press `P`, type `field` and press Enter. Both A* walks enter `(47,0)`
   from `(46,0)`. Press `R` to see the individual prices, 89 and 136,
   then Esc to close the list.
2. Press `P`, type `split 46,0 47,1` and press Enter. One order now enters from
   each watched cell. Press `<` or `>` to inspect their loads. The peak
   falls from two to one without raising either price.
3. Try `repair 46,0=x;47,0=x;47,0=1;46,0=1`. Press `>` to wrap to the
   original, then `>` to close the approach. One price rises to 91. The
   other walk changes but still costs 136. Step forward to close the goal,
   reopen it and finally restore the approach.

Space plays the walks together. They are independent routes, not a schedule.
Each preview starts from the current map. The three shared-goal previews
accept up to 64 Agents on grids of at most 16,384 cells. For `split`,
supply 1–32 open cells. Duplicate watches
count once and the depot never counts. One failed order refuses the whole
split. `field` and `repair` report each Agent's result separately.

## Run grid previews as JSON

Use `--run --preview` instead of `--solver`. Path Lab writes JSON to
standard output and diagnostics to standard error. Try the
`count` command below and check `levels[0].preview` for eight walks and 15 visits.

Only `count`, `walks` and `visits` accept `--budget`. For `repair` and
`visits`, separate up to 16 batches with `;`. `levels[].preview.rounds`
starts with the original map and shows the result after each cumulative
batch. The last batch determines `--strict` success.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview count
```

<details>
<summary>Copy a command for another grid preview</summary>

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'toll 1,0=2'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'yen 10'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'walks 3' --budget 15
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level weighted-detour-7x3 --preview 'fares 4'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'classes 0'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level open-64-g0 --agent 06c5b7cf \
  --preview 'clearance NNEEEEE EENNEEE 10@1:27,33E 10@2:28,33N 20@1:28,34N 20@2:28,33E 30@2:28,33 30@2:28,33 40@1:28,33W 40@8:28,33'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'detours SSEENESS 6'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-detour-7x3 --preview 'turns 10'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'backups 1,0 0,1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level weighted-comb-trap-20x10 --agent bbb6b96c \
  --preview 'backups cap 76 256 1,3 19,4 1,7 19,8 3,9 7,9 12,9 16,9'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-gap-wall-9x9 --preview 'cuts 0 1,4 4,4'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview field
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview 'split 46,0 47,1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview 'repair 46,0=x;47,0=x;47,0=1;46,0=1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --budget 7 --preview 'visits 4 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1'
```

</details>

### Read the preview fields

Use `--agent <iid>` for one Agent or a comma-separated list for a shared
destination. Each run starts without saved choices.
Read `levels[].preview` for the decision and prices as decimal strings.
For example, `toll 1,0=2` returns `replan` with start `[0,0]`. The command
succeeds without `--strict` even though the level reports `all_failed`:
you need a new route before you can play it.

For `count`, read the decimal `count` with its `bound`: `exact` or `at_least`
at the `u64` maximum. For `walks`, `maybe_more` means the list filled its
`cap`. Each entry in `alternatives` has a one-based `rank`, `price` and `walk`.
Both previews report `visits`.

For `fares CAP`, pass an unsigned decimal up to `u128::MAX`. Each entry in
`fares` gives decimal strings `price` and `count` and a `bound` of `exact`
or `more_than`. The latter means the count exceeds `cap`. Both `refused`
and `no_path` omit the menu and fail `--strict`. Only `no_path` proves
disconnection.

For `classes` and `detours`, `count`, `rank` and any `cap` are decimal strings.
`bound` distinguishes `exact`, `at_least` (class count may have saturated)
and `more_than` (more detours exist). Only `selected` includes a rank and walk.

For `clearance`, the example above returns empty `original` and `replacement`
lists, `required` IDs `[10,20,30]`, `edits` of 4 and a shortest `script` of
zero-based corner indices. `invalid`, `impossible` and `refused` fail `--strict`
without a script. Only `impossible` proves that the walks cannot be connected.

For `turns`, check `wallet`, `label_limit`, `thresholds` and `result`.
Only `selected` includes a `fare`, `bends` and `walk`. `unaffordable` means
the wallet falls short. `no_path` means no representable route exists.

For `backups`, read the `total` and both `routes`. Each gives a `fare`,
`walk` and the listed doors it `uses`. `no_pair` means no two routes work.
`backups cap` also reports `ceiling` as decimal text and `node_limit` as a
number. `invalid` means a door needs correcting. Both `turns` and `backups`
can return `refused` with a reason and no partial answer. If the search ran
out of nodes, retry with more before ruling out a pair.

For `visits`, each round reports the actual `visits` and a `source`.
Only `quote` rounds include `total_visits`, `uncapped_price` and the selected
`cell` (null past the end). An `astar_fallback` round still honors the cap.

`field` and `split` return `goal` and `routes` on success. Load Split also
reports `monitors` with individual loads, `peak` and the supporting `cut`.

Yen returns `requested` and `alternatives` with one-based `rank`, `price`
and a `walk` from the Agent in `N`, `E`, `S`, `W` steps (`-` to stay put).
The single Agent's `steps` describes rank one. A refusal has no alternatives.

Door Pairs returns `singles` and `pairs` with cells and effects, without a
playable route.
Toll Windows reports the inclusive range and affected start when applicable.

## Try interchangeable bays in Path Lab

Run `just open-path-lab-corpus mapf`. Use `L` to pick a level. For the named
orders, press `S`, filter with `/grid-mapf-starter`, press Enter twice and
run with `r`. A* checks each trip separately and can miss a collision.
Press `P` to enter a preview. **`any` means every courier may use any Goal.**
Press `r` to rerun the named orders, which the preview leaves intact.

1. On `starter-edge-swap-conflict`, the named swap gives `Mixed`. Try `assign any`.
   Both couriers can stay put. Use `<` and `>` to inspect the assignments.
   This reports a hop bound of zero, with no walks to play.
2. On `starter-wait-required`, try `delays any 3 1,1`. The horizon is tick 3.
   Dates follow **ascending Goal iid**: here B0 is center and B1 is east,
   the reverse of the Rust example's input order. East needs one extra tick.
   Space plays both walks, including waits. Try `delays any 3 1,0` for an
   impossible request or `delays any 3 1,2` to finish without a delay.

Use one complete `JointMapf` case with cell endpoints, 2–64 Agents, at most
64 Goals and 16,384 cells. Omit `--agent` to include everyone. Scheduling
also requires one distinct bay per courier, distinct starts and at most
131,072 cell-ticks including tick zero. Each preview starts from the map.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-edge-swap-conflict --preview 'assign any'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-wait-required --preview 'delays any 3 1,1'
```

Read `levels[].preview.bays` for Goal identifiers and positions. `bound_only`
reports assignments. `scheduled` adds a `walk` per bay (`.` means wait) and
lists zero-based bay indices in `delayed`. `no_rescue` rules out a schedule
at the minimum hop count with these dates and horizon.

## Try departure times in Path Lab

Run `just open-path-lab-corpus mapf` and use `L` to select `starter-wait-required`.
Press `A` and select `f62044a8`. Press `P` and
enter `depart 4 0` to spawn at tick 0 and play through tick 4. The starter
plans the other courier's trip first. Press Space to watch your courier
wait one tick, move north and park at tick 2. Use `<` and `>` to change
the spawn without rerouting the other courier. Starting at 1 still arrives
at 2, but now the courier is absent at tick 0. Starting at 4 is too late.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-wait-required --agent f62044a8 --preview 'depart 4 0'
```

`depart H T` keeps named Goals. Use one complete `JointMapf` case with
explicit Goal links, 2–64 Agents, at most 64 Goals, 16,384 cells and
131,072 cell-ticks including tick zero. Select one Agent and omit `--budget`.
In `levels[].preview`, `fixed` shows traffic from tick zero and `bands`
lists [inclusive departure ranges](dispatch.md#choose-a-spawn-around-fixed-traffic).
`arrived` includes the earliest arrival and a walk starting at `T`.
`miss` rules out that tick for this traffic. `fixed_failed` and `refused`
leave the answer unknown.

## Try a closure in Path Lab

Open `just open-path-lab-corpus mapf`, select `starter-vertex-conflict`,
press `P` and enter `reroute 4 1,1`. The starter issues `SS..` and `.EE.`
in ascending Agent iid order. Each dot is a wait. Both couriers use the
center, so both need new orders. One repair is `ESSW` and `NEES`. Use `<`
and `>` to compare couriers, Space to play and Timeline `h`/`l` to step.
Each request starts from the original map. `P` then `clear` drops the preview.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-vertex-conflict --preview 'reroute 4 1,1' --strict
```

In `levels[].preview`, compare `direct_hits` with `changed_ids`. Only
`repaired` includes `changed_ids`, empty for `reroute 4 0,0`. Try the same
center closure at three different deadlines:

| Request | Result | What you know |
| --- | --- | --- |
| `reroute 2 1,1` | `issue_failed` | The starter could not issue the original plan. |
| `reroute 3 1,1` | `impossible` | No repair meets tick 3. |
| `reroute 256 1,1` | `refused` | The search hits a work limit even though the four-tick detour still works. |

`reroute H X,Y` needs one complete `JointMapf` case with Cell endpoints,
explicit named Goal links, 2–64 Agents, at most 64 Goals and 16,384 cells.
Omit `--budget`. The [repair limits](dispatch.md#reroute-the-fewest-couriers) apply.

## Try waypoint shortcuts in Path Lab

Open `just open-path-lab-corpus any-angle` and select `aa-legal-corner-touch`.
Press `P` and enter `shortcut 3,2 3,2`. Path Lab adds the Agent and Goal as
stops 0 and 3. Press `<` or `>` to inspect each input: it keeps the first
visit to `(3,2)` and skips the second. Press Space to play the two legs.
Try `shortcut` alone to see why the direct leg fails on this map.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/any-angle/world.ldtk \
  --run --level aa-legal-corner-touch --preview 'shortcut 3,2 3,2'
```

Select one independent Agent with `PlanarX/Y` on both endpoints. Use a
unit-cost `GridContinuous` level and omit `--budget`. `levels[].preview`
includes `original` in travel order. A `found` result adds `kept_indices`
(`[0,1,3]` here) and `length` (about 5.841619). A `refused` result gives a
reason. Recheck the original route after editing the map.
