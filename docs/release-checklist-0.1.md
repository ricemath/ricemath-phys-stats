# Release 0.1.0: owner checklist

Release 0.1.0 is prepared locally and has not been published. The owner performs the first publish.
This preparation keeps `publish = false`; no publish command or tag is executed by this row.

1. Review the README, changelog, provenance, validation report and the open points below.
2. Decide whether to keep `tests/fixtures/`, `tools/` and the worker notes in the package.
   The current file list includes them; fixtures are about 0.15 MB (see measured size below).
3. Remove `publish = false` from `Cargo.toml` when authorizing the first publish.
4. Run `tools/gate.sh` and require its last line to be `GATE GREEN`.
5. Run `cargo package --offline --locked --list` on the clean release checkout; review the files.
6. Run `cargo publish --dry-run` and review the package verification result.
7. Run `cargo publish` to publish version 0.1.0.
8. Tag the published release `v0.1.0`.

## Package contents measured during preparation

The list below is the output of `cargo package --offline --locked --list --allow-dirty`.
Cargo includes `tests/fixtures/` and `tools/`, including the oracle generators and lint tools.
Cargo also lists generated `.cargo_vcs_info.json` and `Cargo.toml.orig`.

## Open points carried from PLAN.md

- Bounds use a numpy float model with rounded `math.erfc` and `math.lgamma` in place of libm;
  a different operation order or libm error above an ulp may need the factor 4 of `k`.
- Li-Ma near balance and `onoff_q` near `s_hat` have large tolerance factors by design,
  from rounding `alpha n_off` and the profiled background. The validation report exposes these errors.
- No comparison with pyhf, ROOT, published Feldman-Cousins tables or another package was made.
- Speed remains unmeasured; each Feldman-Cousins grid point needs one acceptance interval.
- MSRV 1.85 is declared and guarded by clippy's `incompatible_msrv` lint; no 1.85 toolchain
  build has been performed.
- No CI workflow file exists; adding one remains an owner step.
