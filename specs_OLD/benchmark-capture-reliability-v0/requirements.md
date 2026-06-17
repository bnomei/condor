# Requirements

## Goal

Harden benchmark report capture so future algorithm waves fail loudly and
diagnosably when Criterion artifacts are incomplete or missing, instead of
silently requiring manual discovery after the fact.

## Requirements

- R001. The benchmark capture path shall validate that the expected Criterion
  artifact inputs exist for every requested scenario before writing a canonical
  benchmark report.
- R002. If one or more expected Criterion artifact inputs are missing, the
  capture command shall fail with a non-zero exit status and report the specific
  missing benchmark ids or artifact paths.
- R003. The missing-artifact failure output shall include a deterministic rerun
  hint that identifies the narrowest safe rerun scope available from the current
  command inputs.
- R004. The Criterion artifact discovery logic used by report capture shall live
  in one shared helper instead of being reconstructed ad hoc at each callsite.
- R005. The implementation shall preserve the current frozen scenario-pack
  contract and report schema for successful captures.
- R006. The new behavior shall be covered by automated tests or deterministic
  fixture-backed verification for both the success path and the missing-artifact
  failure path.
