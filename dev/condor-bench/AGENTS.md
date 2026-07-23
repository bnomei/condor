# Bench crate

`condor-bench` is private (`publish = false`) and owns benchmark lanes,
capture/report writers, output resolution, and deterministic product metadata.

- Depend directly on harness and owner crates. The root facade is dev-only;
  do not make it a normal runtime dependency or consumer API.
- Keep benchmark-only packs in this package's `fixtures/` tree. Correctness
  corpora and oracle fixtures belong in `condor-harness`.
- Generated output is local under the shared `output` resolver; never add
  capture JSON or `artifacts/` output to Git.
- Examples are developer capture, seed, and inspection commands—not consumer
  quickstarts. Keep logical evidence IDs separate from resolved output paths.
- Use targeted metadata/product/capture recipes. Never use plain `cargo bench`;
  use named `just bench-*` recipes and measure only when explicitly requested.
- Do not put runtime algorithms or private candidates here.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
