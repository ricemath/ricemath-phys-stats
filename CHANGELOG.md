# Changelog

## Unreleased

- `python/`: unpublished ctypes package with f64/f32 fixture replay, thread checks and a checked [guide and example](docs/python.md).
- `wasm/`: unpublished WebAssembly module and private JavaScript wrapper with f64/f32 calls, fixture replay and a checked [guide and Node example](docs/wasm.md).
- `capi/`: unpublished C library with 60 numerical entry points, three utilities, tests and a checked [C API document and example](docs/c-api.md).

## 0.1.0 (not yet published)

- Gaussian tails and significance: `normal_sf`, `normal_cdf`, `z_from_p`.
- Stable Poisson probabilities: `poisson_pmf`, `poisson_cdf`, `poisson_sf`.
- Classical Poisson limits: `upper_limit`, `lower_limit`, `central_interval` (Garwood).
- Asimov significance: `asimov_discovery_z`, `asimov_discovery_z_unc`, `asimov_exclusion_z`.
- Observed count significance: `discovery_p_value`, `lr_discovery_z`, `discovery_count`.
- CLs method and expected bands: `cls_values`, `cls_upper_limit`, `cls_expected_limits`.
- Feldman-Cousins Poisson intervals: `fc_acceptance`, `fc_interval`.
- Asymptotic profile likelihood: `p_value_from_q`, `p_value_q_tilde`, `cls_from_q`,
  `expected_cls_limit`.
- On/off profile likelihood: `li_ma_z`, `onoff_profile_b`, `onoff_q`.
- Look-elsewhere corrections: `gross_vitells_p_global`, `trials_factor`, `sidak_p_global`.
- All 30 functions are re-exported at the crate root, support f32 and f64, allocate nothing,
  and work without std. Shared API: sealed `Float` trait using libm, `Error` and input checks.
- Generated fixtures use a 60-digit mpmath oracle, an independent mpmath route, scipy/numpy
  comparisons and property tests; tolerance factors come from a float model of the stated operations.
  The gate replays fixtures and compares [the validation report](docs/validation-report.json),
  whose measured route O errors are listed in the README.
- Offline gate, provenance records, specs and lint standard v1 in `tools/lint/`.
  Publishing remains disabled until the owner performs the first publish.
