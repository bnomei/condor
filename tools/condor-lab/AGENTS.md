# Condor Lab

`condor-lab` is a private, read-only terminal UI over `condor-bench` catalog
surfaces.

- Its only local runtime dependency is `condor-bench`. Do not add root facade,
  domain-crate, fixture, or benchmark-runner dependencies.
- Render bench-owned catalog data and logical evidence IDs. Do not parse
  generated JSON, require evidence files, execute benchmarks, download data,
  or mutate output.
- Keep the model deterministic and presentation-only: grouping, navigation,
  summaries, and terminal rendering belong here; domain logic does not.
- Use `just test-condor-lab` or the focused empty-evidence route for UI work.
  Keep terminal behavior deterministic and safe without generated evidence.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
