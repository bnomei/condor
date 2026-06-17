# Community Benchmark Atlas v0

`condor::community_benchmark_atlas::CommunityBenchmarkAtlas` is the canonical
Condor-owned atlas surface for the first benchmark families derived from
community suites such as Moving AI and Iron Harvest.

It records local family metadata, provenance notes, and normalized scenario
rows for Condor-authored starter fixtures. It does not claim official benchmark
parity with the cited suites and it does not require vendored third-party map
or scenario files.

## Rust surface

Use:

- `condor::community_benchmark_atlas::CommunityBenchmarkAtlas::families()`
- `condor::community_benchmark_atlas::CommunityBenchmarkAtlas::scenario_index()`

Each family row exposes:

- `family_id`
- `display_name`
- `source_name`
- `source_url`
- `citation`
- `derivation_mode`
- `supported_problem_models`
- `manifest_path`
- `local_fixture_status`
- `inspiration_note`
- `rationale`

Each scenario row exposes:

- `family_id`
- `scenario_id`
- `benchmark_path`
- `manifest_path`
- `local_availability`
- `width`
- `height`
- `movement_model`
- `cost_model`
- `benchmark_reason`
- `start`
- `goal`
- `source_name`
- `source_url`
- `citation`
- `derivation_mode`
- `inspiration_note`

## Canonical export

```sh
cargo run --example capture_community_benchmark_atlas
```

Default output path:

```text
artifacts/catalogs/community-benchmark-atlas-v0.json
```

Optional override:

```sh
cargo run --example capture_community_benchmark_atlas -- /tmp/community-benchmark-atlas.json
```

## Benchmark and regression use

The atlas now feeds Condor's canonical grid benchmark and regression path, not
just catalog browsing.

Canonical benchmark report:

```sh
cargo run --example capture_benchmark_report -- community-derived astar
```

Reusable diagnostics example:

```sh
cargo run --example inspect_astar_rooms -- community-derived mai-rts-frontier-96x64
```

Correctness and capture verification:

```sh
cargo test --test community_derived_benchmark_correctness_v0
cargo test --test community_derived_benchmark_capture_v0
```

## Current derived families

- `mai-rts-frontier`: Condor-owned RTS-style frontier pressure derived from
  Moving AI ideas about lower-linearity map structure and bucketed query
  selection.
- `ih-raster-choke`: Condor-owned choke and detour pressure inspired by Iron
  Harvest's rasterization-sensitive cross-surface stress cases.

The research basis for those families is captured in
`docs/community-benchmark-derived-research-v0.md`.
