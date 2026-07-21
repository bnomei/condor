Recommendation: one facade, four domain packages, private tooling

The right target is not one crate per algorithm. It is a workspace with:

- one public entry point: condor-pathfinding, imported as condor;
- four small-to-medium published implementation packages, grouped by stable problem domain;
- four private workspace packages for harnesses, benchmarks, the Lab, and experiments;
- no loops, historical specs, benchmark captures, TUI dependencies, or experimental stubs in the published runtime graph.

That caps the public crates.io surface at five packages total, including the existing facade.

                                  crates.io
┌───────────────────────────────────────────────────────────────────────┐
│                        condor-pathfinding                             │
│                 package name; library name `condor`                   │
│           curated modules, re-exports, SolverPortfolio                │
└──────────────┬──────────────────┬──────────────────┬──────────────────┘
               │                  │                  │
               ▼                  ▼                  ▼
┌────────────────────┐ ┌────────────────────┐ ┌────────────────────┐
│ condor-...-grid    │ │ condor-...-geometry│ │ condor-...-navmesh │
│ Grid algorithms    │ │ Polygonal search   │ │ Navmesh + routing  │
│ Any-angle on grids │ │ Visibility/SP maps │ │ optional Polyanya  │
│ Replanning + MAPF  │ │ Continuous paths   │ └──────────┬─────────┘
└──────────┬─────────┘ └──────────┬─────────┘            │
           │                      │                      │
           └──────────────┬───────┴──────────────────────┘
                          ▼
               ┌────────────────────┐
               │ condor-...-core    │
               │ neutral shared     │
               │ types only         │
               └────────────────────┘

                         repository only
┌──────────────────┐ ┌──────────────────┐ ┌──────────────┐ ┌──────────────────┐
│ condor-harness   │ │ condor-bench     │ │ condor-lab   │ │ condor-experiments│
│ fixtures/oracles │ │ Criterion/reports│ │ TUI/tool     │ │ candidate solvers │
│ conformance      │ │ evidence catalogs│ │              │ lane stubs          │
│ publish = false  │ │ publish = false  │ │ publish=false│ │ publish = false    │
└─────────┬────────┘ └─────────┬────────┘ └──────┬───────┘ └─────────┬────────┘
          └────────────────────┴─────────────────┴────────────────────┘
                    dependencies point upward only

Why the current package should be split

The current package is not merely “large”; it mixes different ownership and dependency layers:

- The root publishes algorithms and user contracts alongside benchmark capture, progress trackers, scorecards, readiness catalogs, story catalogs, community metadata, and Condor Lab itself in the same [module surface](file:///Users/bnomei/PROJECTS/condor/src/lib.rs#L44-L80).
- Consequently, ordinary library consumers resolve ratatui, crossterm, serde_json, and TOML-related infrastructure through the [normal dependency list](file:///Users/bnomei/PROJECTS/condor/Cargo.toml#L66-L80).
- Runtime contract modules also embed benchmark or fixture manifests. For example, [any-angle contracts include benchmark packs and oracle machinery](file:///Users/bnomei/PROJECTS/condor/src/any_angle.rs#L1-L27), while [polygon geometry includes fixture loading](file:///Users/bnomei/PROJECTS/condor/src/polygonal.rs#L1-L31).
- cargo package --list --allow-dirty currently includes 658 files, including:
- 83 under src;
- 31 fixtures;
- 39 examples;
- 109 test files;
- 9 benchmark files;
- 102 documentation files;
- repository operations material such as workflows and configuration.

This is a responsibility and dependency-direction problem, not an argument for dozens of algorithm packages.

The five published packages

Names below are provisional until crates.io availability and ownership are confirmed.

Package
Role
Contents
Dependencies
condor-pathfinding
Facade
Curated re-exports, compatibility module paths, SolverPortfolio, feature forwarding
Core and enabled domain packages
condor-pathfinding-core
Shared substrate
Only genuinely cross-domain value types and generic outcome/status contracts
Ideally none, possibly thiserror
condor-pathfinding-grid
Grid domain
Static grid, preprocessing, any-angle-on-grid, replanning, Field D*, flow fields, hierarchy, MAPF
Core
condor-pathfinding-geometry
Continuous domain
Polygon scenes, visibility graph, topological fracture search, shortest-path maps
Core
condor-pathfinding-navmesh
Navmesh domain
Navmesh substrate, channel search, TA*, TRA*, optional external Polyanya adapter
Core + geometry

core needs a strict admission rule

core must not become a miscellaneous dumping ground. An item belongs there only if:

1. at least two published domains need it;
2. it has no algorithm or fixture policy;
3. it creates no upward dependency;
4. its semantics are stable enough to become a shared public type.

The current code provides two concrete reasons for a small core:

- Any-angle grid and interpolated replanning use the continuous Point2 type currently owned by polygonal.
- Generic search outcome/status concepts are used across grid and continuous contracts.

Grid, grid Point, concrete paths, domain errors, algorithms, manifests, serialization, and benchmark types do not belong in core.

Group algorithms by input model, not by algorithm name

The current code already organizes solvers around lane-specific contracts rather than one universal abstraction:

- Pathfinder
- AnyAnglePathfinder
- PolygonPathfinder
- NavmeshPathfinder
- GridReplanner
- InterpolatedGridReplanner

The [algorithm module documents these lane groupings](file:///Users/bnomei/PROJECTS/condor/src/algorithms/mod.rs#L1-L28), and the public API curation explicitly rejects inventing a universal cross-model solver trait or runtime dispatcher ([non-goal](file:///Users/bnomei/PROJECTS/condor/docs/public-api-curation-v0.md#L41-L44)).

Therefore:

- A*, BFS, Dijkstra, JPS, RSR, HPA*, JPS+, D* Lite, Field D*, any-angle grid search, and MAPF stay as modules in the grid package.
- Visibility graph and continuous prepared maps stay in the geometry package.
- Channel search, TA*, TRA*, and Polyanya stay in the navmesh package.
- No algorithm-specific package.
- No algorithm-specific Cargo feature.

The private workspace packages

condor-harness

publish = false; owns:

- benchmark and conformance fixture manifests;
- TOML/JSON parsing and materialization;
- exact differential oracles;
- cross-domain contract suites;
- scenario generators that exist only to test or benchmark;
- artifact-load errors related to repository data.

Production packages must never normally depend on this crate. Instead:

condor-harness ─────▶ grid / geometry / navmesh
       ▲
       │
condor-bench

This reverses the current coupling: fixtures consume domain APIs rather than domain APIs embedding fixtures.

Some loader functions are currently public, so moving them will be an intentional 0.4.0 API decision. Before removal, classify each as:

- genuine consumer functionality — keep in the owning domain;
- examples/test corpus — move to harness;
- benchmark evidence — move to bench;
- historical/project governance — archive.

condor-bench

publish = false; owns:

- all Criterion targets;
- benchmark scenario selection;
- Criterion filesystem capture parsing;
- scorecards and progress reports;
- benchmark evidence catalogs;
- generated report models used by Condor Lab.

This is where criterion, serde_json, and benchmark capture dependencies belong. Keep autobenches = false and preserve the existing named benchmark lanes so a workspace migration does not suddenly auto-discover expensive targets.

condor-lab

publish = false; owns:

- the condor-lab binary;
- ratatui;
- crossterm;
- its model and presentation layer.

It should read generated evidence or use condor-bench’s private report library. It should not be a module in the public pathfinding facade.

condor-experiments

publish = false; owns the eight current candidate stubs now gated by experimental-lane-stubs. Those stubs are currently explicitly [co-located with production algorithms](file:///Users/bnomei/PROJECTS/condor/src/algorithms/mod.rs#L52-L69), while their mapping is maintained separately in the [lane stub map](file:///Users/bnomei/PROJECTS/condor/docs/lanes/implementation-stub-map.md#L1-L24).

Remove the public experimental-lane-stubs feature in the 0.4.0 transition. Experiments should never be a normal dependency of the facade.

Users still get one dependency and one import surface

The standard setup remains:

[dependencies]
condor-pathfinding = "0.4"

use condor::{AStar, Grid, Pathfinder, Point, SearchRequest};

Keep the existing package/library distinction:

- crates.io package: condor-pathfinding;
- Rust library name: condor.

The facade should preserve:

- curated root exports such as condor::AStar;
- useful module paths such as condor::algorithms::astar::AStar, where they are part of the supported surface;
- SolverPortfolio as compile-time discovery and recommendation;
- domain-specific traits rather than introducing runtime dispatch.

Implementation packages must define each type exactly once. The facade then re-exports those types; it must not add duplicate wrapper types purely to hide the split.

The implementation packages will still be publicly visible on crates.io because Cargo cannot publish a facade that has normal dependencies on unpublished packages. Their READMEs should state:

Implementation package for Condor. Most users should depend on condor-pathfinding.

But they still require real SemVer discipline because downstream projects can depend on them directly.

Feature policy: coarse, additive, default to everything

A reasonable facade feature model is:

[features]
default = ["full"]
full = ["grid", "polygonal", "navmesh", "polyanya"]

grid = ["dep:condor-pathfinding-grid"]
polygonal = ["dep:condor-pathfinding-geometry"]
navmesh = ["polygonal", "dep:condor-pathfinding-navmesh"]
polyanya = ["navmesh", "condor-pathfinding-navmesh/polyanya"]

Rules:

1. Default users receive the complete supported library.
2. No feature per algorithm.
3. No benchmark, fixture, Lab, story, readiness, or experiment features.
4. Features remain additive, matching the [Cargo feature guidance](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification).
5. Use dep:... so internal package names do not become accidental public features.
6. Treat removing anything from default as a breaking change; Cargo explicitly notes that changing default features can be SemVer-incompatible.
7. Test only meaningful combinations:
- default/full;
- grid-only;
- polygonal-only;
- navmesh, which implies polygonal;
- all features;
- no-default facade compilation.

Because today's --no-default-features still compiles almost everything, introducing this feature model changes that behavior. It should be part of the planned 0.4.0 boundary, not slipped into a 0.3.x patch.

New algorithms follow a promotion lifecycle, not a feature toggle

The existing [lane documentation is already declared canonical](file:///Users/bnomei/PROJECTS/condor/docs/lanes/README.md#L1-L30), and the promotion system already defines a shared lifecycle, evidence schema, gates, and portfolio policy ([promotion overview](file:///Users/bnomei/PROJECTS/condor/docs/promotion/README.md#L1-L16)). Build on that rather than introducing another planning system.

A future solver should move through:

┌───────────────┐
│ Planned lane  │  manifest + contract + oracle strategy
└───────┬───────┘
        ▼
┌────────────────────┐
│ Private experiment │  local type implements the real domain trait
│ condor-experiments │
└─────────┬──────────┘
          ▼
┌────────────────────┐
│ Conformance        │  shared request/result/error semantics
│ Differential       │  exact oracle where available
│ Benchmark evidence │  representative corpus, no cherry-picked fixture
└─────────┬──────────┘
          ▼
┌────────────────────┐
│ Domain candidate   │  moved into grid/geometry/navmesh
│ Public but not yet │  added to facade only after API review
│ recommended        │
└─────────┬──────────┘
          ▼
┌────────────────────┐
│ Supported /        │  SolverPortfolio may recommend it
│ recommended        │
└────────────────────┘

Promotion requirements:

- implement the appropriate existing lane trait;
- use the lane’s request, result, error, stats, and path semantics;
- pass the same contract tests as peer solvers;
- pass an exact differential suite when an oracle exists;
- provide deterministic diagnostics;
- add benchmark evidence before claims about performance;
- pass facade API review before root re-export;
- update SolverPortfolio only after recommendation gates pass.

MAPF needs special honesty. The current module explicitly describes itself as a bounded foundation, not a complete or optimal MAPF solver ([module contract](file:///Users/bnomei/PROJECTS/condor/src/mapf.rs#L1-L18)). Keep it in a foundation or preview tier until a proper MAPF contract and solver meet promotion gates. Compilation must not imply maturity.

Documentation should have six distinct layers

The repository currently has overlapping user guidance, roadmaps, lane records, scorecards, release evidence, and historical material. Restructure by audience and source of truth:

README.md
docs/
  guide/
    choosing-a-solver.md
    grid-quickstart.md
    polygonal-quickstart.md
    navmesh-quickstart.md
    replanning-quickstart.md
    features.md
    migration-0.3-to-0.4.md

  contributing/
    architecture.md
    crate-boundaries.md
    testing.md
    adding-an-algorithm.md
    release-process.md

  lanes/                         # existing canonical research/planning records
  promotion/                     # existing lifecycle and evidence policy
  archive/                       # superseded roadmaps and old planning packets

artifacts/                       # generated benchmark evidence; never packaged

In addition:

1. Facade rustdoc is the canonical consumer API reference.
2. Domain rustdoc explains algorithms and contracts at implementation depth.
3. README and guide contain installation, quickstarts, and solver selection.
4. Lane manifests remain the source of truth for research lifecycle.
5. SolverPortfolio remains the source of truth for end-user recommendations.
6. Generated benchmark evidence belongs under artifacts, not handwritten user docs.
7. Historical roadmaps should move to docs/archive and never enter crates.io packages.

Avoid copying readiness claims into five locations. CI should verify that published recommendations agree with lane promotion status rather than maintaining more runtime readiness catalogs.

Cargo workspace and publishing design

Keep the root as a non-virtual workspace with the existing package as the facade. This minimizes migration risk and preserves root commands and paths.

[workspace]
resolver = "3"
members = [
    "crates/*",
    "dev/*",
    "tools/*",
    "experiments/*",
]

[workspace.package]
version = "0.4.0"
edition = "2024"
rust-version = "1.93"
license = "MIT"
repository = "https://github.com/bnomei/condor"

[workspace.dependencies]
condor-pathfinding-core = {
    path = "crates/core",
    version = "0.4.0",
}
condor-pathfinding-grid = {
    path = "crates/grid",
    version = "0.4.0",
}
condor-pathfinding-geometry = {
    path = "crates/geometry",
    version = "0.4.0",
}
condor-pathfinding-navmesh = {
    path = "crates/navmesh",
    version = "0.4.0",
}

Important Cargo rules:

- Resolver 3 is appropriate because the workspace uses edition 2024 and the project MSRV is above its Rust 1.84 requirement. It also changes incompatible-Rust-version resolution to fallback behavior; see the [resolver reference](https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions).
- Workspace inheritance is explicit through { workspace = true }; see [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html).
- Internal published dependencies need both path and version. Cargo uses the path locally and the registry version after publication, as documented under [multiple dependency locations](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations).
- publish = false is correct for harnesses, benchmarks, tools, and experiments.
- A published package must never normally depend on a publish = false package.
- Use the same version for the five published packages initially. This is operational lockstep, not a promise that every package must remain lockstep forever.
- Use normal compatible requirements such as version = "0.4.0", not =0.4.0, unless genuine exact coupling is discovered.

Current Cargo supports native [workspace publishing](https://doc.rust-lang.org/cargo/commands/cargo-publish.html). Cargo 1.90 introduced dependency-compatible workspace verification and ordering; the current local Cargo is 1.96. The release path can therefore be:

cargo publish --workspace --dry-run
cargo publish --workspace

Cargo verifies interdependent packages through a local registry overlay and uploads in dependency-compatible order. Publication is still not atomic: if an upload fails, some versions may already exist and the failed subset must be retried.

The proposed four new implementation packages also fit within crates.io’s current burst allowance of five new packages, but package-name availability must be checked before finalizing names.

Packaging policy

Replace the current broad exclude maintenance with explicit per-package include allowlists.

Each published implementation package should generally contain only:

- src/**;
- its package README;
- required license material;
- narrowly selected compile-time assets, if genuinely unavoidable.

The facade should additionally include only a handful of consumer examples.

It should not package:

- tests/** unless packaged-source testing requires particular files;
- benches/**;
- repository fixture corpora;
- docs/lanes/**;
- archived roadmaps;
- generated artifacts;
- .github;
- .config;
- Justfile;
- Lab resources;
- experiments;
- loops, specs, or specs_OLD.

Cargo’s publishing guidance recommends cargo package --list and notes the hard 10 MB archive limit; see [Publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html#packaging-a-crate).

Migration plan

Phase 0 — Freeze the architecture contract

Before moving code:

1. Record the 0.3.0 public API, root re-exports, module paths, and feature set.
2. Assign every current pub mod to:
- facade;
- core;
- grid;
- geometry;
- navmesh;
- harness;
- bench;
- Lab;
- experiment;
- archive/remove.
3. Decide which public fixture/catalog functions are truly consumer APIs.
4. Confirm package names and crates.io ownership.
5. Write one crate-boundary ADR with the permitted dependency graph.

Gate: every current module has exactly one future owner, with no unresolved grid/geometry/navmesh cycle.

Phase 1 — Establish the workspace and remove clear tooling

1. Add [workspace] while retaining the root package.
2. Extract Condor Lab.
3. Extract benchmark capture/reporting and Criterion targets.
4. Extract readiness, scorecard, story, and community catalogs from the runtime package.
5. Move experimental stubs into condor-experiments.
6. Preserve existing explicitly named test and benchmark targets.

Gate:

- default facade dependency tree no longer contains ratatui, crossterm, or criterion;
- benchmark/report-only serde_json and TOML dependencies are gone from the runtime graph;
- the public package archive contains no repository operations material.

Phase 2 — Reverse fixture and oracle dependencies

1. Create condor-harness.
2. Move embedded benchmark packs, materializers, and test-only generators into it.
3. Move exact differential oracles that are not runtime validation into it.
4. Split the current cross-domain artifact error type into:
- domain runtime errors owned by domains;
- artifact/load errors owned by the harness.
5. Retain only runtime invariants in production crates.

Gate: production domains never depend on condor-harness; all harness dependencies point toward production packages.

Phase 3 — Extract the shared core

Move only confirmed cross-domain types, probably beginning with:

- Point2;
- generic search outcome/status;
- genuinely neutral diagnostic primitives.

Preserve old facade and domain paths via re-exports.

Gate: core has no dependency on grid, geometry, navmesh, serialization, fixtures, or algorithms.

Phase 4 — Extract production domains one at a time

Recommended order:

1. geometry;
2. grid;
3. navmesh;
4. reduce the root package to the facade.

After each extraction:

- preserve curated facade imports;
- preserve supported module paths where possible;
- run the owning domain’s tests;
- run facade public-surface tests;
- inspect the dependency graph for cycles or new heavyweight dependencies.

Test ownership should become:

Existing target
Future owner
grid_core, grid_preprocessing, any_angle, replanning, mapf
Grid package
continuous
Geometry package
navmesh
Navmesh package
product_surface
Facade
benchmark_metadata, story
Harness/bench
cross-domain exact comparisons
Harness

Phase 5 — Rebuild docs around the facade

1. Make README and facade rustdoc the consumer start.
2. Move detailed algorithm documentation next to its domain crate.
3. Keep lane and promotion docs canonical for contributors.
4. Archive superseded roadmap packets.
5. Add an explicit 0.3 → 0.4 migration guide.
6. Generate benchmark/readiness reports instead of publishing them as runtime modules.

Phase 6 — Release 0.4.0

Use 0.4.0 because the desired cleanup likely includes real breaking changes:

- removal of experimental-lane-stubs;
- removal or relocation of public fixture/catalog APIs;
- changed --no-default-features behavior;
- possible removal of accidental public module paths.

Preserve all curated solver imports to keep the normal migration small.

CI and release gates

For every change:

- narrow owning-package tests;
- facade public-surface tests;
- existing resource-safe Justfile recipes updated for package ownership.

At final workspace boundaries:

1. cargo fmt --all;
2. cargo clippy --all-targets --all-features -- -D warnings;
3. relevant nextest targets;
4. doctests;
5. facade feature matrix;
6. cargo tree assertions against accidental TUI/benchmark dependencies;
7. SemVer comparison against the prior facade release;
8. cargo package --list for every published package;
9. reject prohibited archive paths;
10. build and test unpacked package artifacts;
11. cargo publish --workspace --dry-run;
12. docs.rs build with the intended feature set;
13. only then cargo publish --workspace.

Retirement scope

- loops/** is already excluded from the current package and should remain outside the workspace and architecture.
- There is no indexed directory, module, or reference named “sparks”.
- If “sparks” meant specs/, both specs/ and specs_OLD/ should be treated as archive/retirement inputs, not as active architecture or publish contents.
- Physical deletion can be a separate reviewed change after checking whether any canonical lane or promotion documents still link to them.

Immediate first implementation slice

The safest first code change is only the workspace shell plus Condor Lab extraction:

1. add the non-virtual workspace with resolver 3;
2. move condor_lab and its binary into tools/condor-lab;
3. mark it publish = false;
4. move ratatui and crossterm there;
5. update the Justfile;
6. verify the facade’s public API and package archive are otherwise unchanged.

That proves the workspace and dependency-direction model with minimal algorithm risk before touching any production domain.

No repository files were changed during this planning pass. The checkout remains clean on main, four commits ahead of origin/main.

Research and audit commands

- cargo package --list --allow-dirty — exit 0, target condor-pathfinding; 658 packaged files.
- git status --short --branch — exit 0; clean checkout, ahead 4.
- cargo metadata --no-deps --format-version 1 — exit 0; one current package, condor-pathfinding 0.3.0.
- Temporary two-package cargo publish --workspace --dry-run probe — exit 0; current Cargo skipped the publish = false member and verified the publishable package.
- Crates.io name-availability API probe — shell exited 0 but the API returned HTTP 403, so package-name availability remains unresolved.
- No format, Clippy, or test commands were run because this was a read-only architecture and publishing investigation.
