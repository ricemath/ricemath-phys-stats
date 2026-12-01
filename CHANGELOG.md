# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the private
  bracketing solver.
- `normal` (Gaussian tails and the significance of a p-value), `poisson` (stable Poisson probabilities)
  and `limits` (classical Poisson limits), with unit tests and the replay of every fixture row (f64 and
  f32).
- Stub modules and specs for the other 21 functions; fixtures for all 30 functions from an mpmath oracle
  at 60 digits, an independent mpmath route and scipy values; tolerance factors from a float model of the
  stated operations; fixture and spec checks in the gate.
