# ecosystem-productization-selection C002 -- solver-portfolio-catalog-export

Status: `emit-spec`

Comparison outcome:
- the landed `solver-portfolio-catalog-v0` packet centralizes the matrix for
  Rust callers
- broader docs/tooling consumers still lack one canonical machine-readable
  export artifact
- the repo already uses example-driven JSON artifact captures as thin
  user-facing tooling surfaces

Decision:
- emit `solver-portfolio-catalog-export-v0`

Smallest honest next move:
- implement `solver-portfolio-catalog-export-v0/T001`
