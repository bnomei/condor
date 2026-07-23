# Harness crate

`condor-harness` is private (`publish = false`) and owns shared fixture
loaders, corpus provenance, oracle helpers, and fixture-backed conformance.

- Depend directly on owner crates. The root `condor` facade is dev-only; never
  restore it as a normal dependency or blanket re-export.
- Keep authoritative fixtures under this package's `fixtures/` tree. Load them
  through package-local paths; never read root fixtures or tracked artifacts.
- Own corpus-backed conformance, story coverage, and opt-in oracle
  differentials. Keep fixture-free runtime semantics in the owner crate and
  capture/report evidence in `condor-bench`.
- Use the narrow conformance or story recipe. Exact oracle and stress routes
  are opt-in; do not broaden them as ordinary validation.
- Do not add runtime algorithms, Criterion work, or generated report output.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
