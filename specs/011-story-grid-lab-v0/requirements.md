# Requirements: 011-story-grid-lab-v0

Corpus wave **S1**. Documents shipped multi-query grid story lab.

R001: THE SYSTEM SHALL provide `fixtures/story_grid_lab_pack_v0.toml` with multi-query families open-field, rooms-doors, warehouse, comb-traps, choke, and maze.

R002: THE SYSTEM SHALL load the pack via `ScenarioPackKind::StoryGridLab` / `load_story_grid_lab_pack()`.

R003: THE SYSTEM SHALL enforce discrimination gates (≥50% scenarios, ≥15% relative where ranking is claimed) via `tests/support/story_gate.rs` and `tests/story_grid_lab_pack_v0.rs`.

R004: THE SYSTEM SHALL keep candid theses in `StoryFamilyCatalog` aligned with gates that pass (no JPS-on-open dominance claim for Condor 4-way).

R005: THE SYSTEM SHALL support stress-nightly open-field-128 under `CONDOR_STORY_STRESS=1` without bloating default CI.

R006: THE SYSTEM SHALL NOT claim official Moving AI publication parity from this lab pack.
