# Go package physstats

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, Float, errors, fixture reader and Asimov significances | done |
| 2 | Normal tails and asymptotic profile likelihood | done |
| 3 | Poisson probabilities | done |
| 4 | Look-elsewhere and on/off statistics | done |
| 5 | Observed-count significance | done |
| 6 | CLs values and limits | done |
| 7 | Feldman-Cousins and classical Poisson limits | done |
| 8 | User document, checked examples and README link | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/phys-stats`; the package name is
`physstats`. The package uses the standard library only: no third-party module, cgo or Rust library is needed.

Install from the module proxy:

```sh
go get ricemath.com/phys-stats@latest
```

See [go/README.md](../go/README.md) for the short guide and [go/INSTALL.md](../go/INSTALL.md) for all install ways.

## API

Functions return `(value, error)`; check errors before using values. `Float` is `~float32 | ~float64`.
Select precision with `NormalSf(float32(3))` or `NormalSf[float64](3)`; named float types also work.
Counts use `uint32`, up to 1,000,000; checked Poisson means allow up to 10,000,000 expected events.
See [Go comments](../go/) and [Rust specs](../spec/) for domains and validation order.
Quantities are dimensionless event numbers or ratios; Z uses Gaussian standard deviations and one-sided
`p = 1 - Phi(Z)`. Confidence levels are in `(0, 1)`. Arrays retain Rust component order.

| Rust function | Go function | Value and units |
|---|---|---|
| `normal_sf` | `NormalSf` | Upper-tail probability Q(z) |
| `normal_cdf` | `NormalCdf` | Lower-tail probability Phi(z) |
| `z_from_p` | `ZFromP` | One-sided Z, standard deviations |
| `poisson_pmf` | `PoissonPmf` | Probability P(N = n) |
| `poisson_cdf` | `PoissonCdf` | Probability P(N <= n) |
| `poisson_sf` | `PoissonSf` | Probability P(N >= n), including n |
| `upper_limit` | `UpperLimit` | Upper Poisson mean, expected events |
| `lower_limit` | `LowerLimit` | Lower Poisson mean, expected events |
| `central_interval` | `CentralInterval` | [lower, upper] means, expected events |
| `asimov_discovery_z` | `AsimovDiscoveryZ` | Median discovery Z, standard deviations |
| `asimov_discovery_z_unc` | `AsimovDiscoveryZUnc` | Median discovery Z with absolute background uncertainty sigma_b, standard deviations |
| `asimov_exclusion_z` | `AsimovExclusionZ` | Median exclusion Z, standard deviations |
| `discovery_p_value` | `DiscoveryPValue` | [p, Z], probability and standard deviations |
| `lr_discovery_z` | `LrDiscoveryZ` | Signed likelihood-ratio Z, standard deviations |
| `discovery_count` | `DiscoveryCount` | Smallest discovery count, uint32 events |
| `cls_values` | `ClsValues` | [CLs+b, CLb, CLs], dimensionless |
| `cls_upper_limit` | `ClsUpperLimit` | Signal upper limit, expected events |
| `cls_expected_limits` | `ClsExpectedLimits` | Five signal limits for -2, -1, 0, +1, +2 sigma background quantiles, expected events |
| `fc_acceptance` | `FcAcceptance` | Inclusive [low, high] counts, uint32 events |
| `fc_interval` | `FcInterval` | First and last accepted signal means on the caller's grid, expected events |
| `p_value_from_q` | `PValueFromQ` | [p, Z], probability and standard deviations |
| `p_value_q_tilde` | `PValueQTilde` | Boundary-adjusted [p, Z], probability and standard deviations |
| `cls_from_q` | `ClsFromQ` | Asymptotic CLs, dimensionless |
| `expected_cls_limit` | `ExpectedClsLimit` | Expected upper limit, sigma units |
| `li_ma_z` | `LiMaZ` | Signed on/off Z, standard deviations |
| `onoff_p_bi` | `OnoffPBi` | Exact binomial p-value of an on/off count |
| `onoff_z_bi` | `OnoffZBi` | Significance of that p-value, standard deviations |
| `fc_gauss_acceptance` | `FcGaussAcceptance` | Feldman-Cousins acceptance interval of a Gaussian |
| `fc_gauss_interval` | `FcGaussInterval` | Feldman-Cousins interval of a Gaussian mean |
| `fc_gauss_interval_sigma` | `FcGaussIntervalSigma` | The same with a standard deviation |
| `onoff_profile_b` | `OnoffProfileB` | Profiled on-region background, expected events |
| `onoff_q` | `OnoffQ` | Profile likelihood statistic q(s), dimensionless |
| `gross_vitells_p_global` | `GrossVitellsPGlobal` | Global p-value bound, dimensionless; not clipped to one |
| `trials_factor` | `TrialsFactor` | Global/local tail ratio, dimensionless |
| `sidak_p_global` | `SidakPGlobal` | Global probability for independent trials |
| `beta_cdf` | `BetaCdf` | Regularized incomplete beta function, dimensionless |
| `beta_quantile` | `BetaQuantile` | Inverse of `BetaCdf`, dimensionless |
| `fraction_interval_bayes` | `FractionIntervalBayes` | Credible interval [low, high] of a fraction, dimensionless |
| `fraction_median_bayes` | `FractionMedianBayes` | Posterior median of a fraction, dimensionless |
| `fraction_interval_exact` | `FractionIntervalExact` | Clopper-Pearson interval [low, high], dimensionless |
| `fraction_interval_wilson` | `FractionIntervalWilson` | Wilson interval [low, high], dimensionless |
| `count_ratio_interval` | `CountRatioInterval` | Limits of the ratio of two count rates, dimensionless; no upper limit gives hasHigh false |
| `hardness_ratio_interval` | `HardnessRatioInterval` | Limits [low, high] of the hardness ratio in [-1, 1], dimensionless |
| `cash` | `Cash` | Cash statistic of binned counts, dimensionless |
| `cstat` | `Cstat` | C statistic of binned counts, dimensionless |
| `cstat_expected` | `CstatExpected` | [mean, variance] of `Cstat` under the model |
| `wstat` | `Wstat` | W statistic of on/off counts, dimensionless |

| Rust type or error variant | Go name | Representation |
|---|---|---|
| `Float` | `Float` | Generic floating-point constraint |
| `f32`, `f64` | `float32`, `float64` | Numerical arguments and results |
| `u32` | `uint32` | Counts and count endpoints |
| `[T; 2]`, `[T; 3]`, `[T; 5]` | `[2]T`, `[3]T`, `[5]T` | Fixed-size output arrays |
| `Result<V, Error>` | `(V, error)` | Value and error return pair |
| `Error` | `error` | Standard Go error interface |
| `Error::InvalidInput { name, reason }` | `InvalidInputError`, `ErrInvalidInput` | Pointer error with Name and Reason fields; sentinel for errors.Is |
| `Error::NoValue { reason }` | `NoValueError`, `ErrNoValue` | Pointer error with Reason field; sentinel for errors.Is |

`Version` is the corresponding Rust crate version. Rust's `MAX_COUNT` and `MAX_MEAN` have no exported Go constants; the
same limits are checked internally.

## Errors

Classify the two sentinels with `errors.Is(err, physstats.ErrInvalidInput)` or
`errors.Is(err, physstats.ErrNoValue)`, including errors wrapped with `fmt.Errorf("context: %w", err)`.
Use `errors.As` with `*physstats.InvalidInputError` for `Name` and `Reason`, or `*physstats.NoValueError` for `Reason`.
Invalid input names the first invalid argument; no value means valid inputs yield no usable result or exceed search bounds.
Go error texts match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

The checked error example below shows the first error row of `cases.tsv`: `normal_sf` with NaN returns `InvalidInput:z`.

## Results and bits

Go functions take the Rust code's steps, but Go's `math` transcendental algorithms differ from Rust's `libm`.
Go computes `float32` transcendental operations in `float64` before rounding. Results can differ in the last bits:
Go results are not bit-identical to Rust.
Owner decision 2026-12-10: Go may differ from Rust by at most 1 ulp of the result, in the precision of that result.
`float32` results are computed in `float64` and then rounded to `float32`; `float64` results are within 1 ulp of libm.
The test `d5_cross_binding_bit_equality` in `tests/sverif.rs` holds this rule: a Go value 1 ulp from the Rust value passes,
a value 2 ulp away fails.
Full tolerance rule, the same in `tests/sverif.rs` (`go_ill_conditioned`, `go_accepts`):
- A well-conditioned row: the Go value is within exactly 1 ulp of the Rust value, in the precision of that result
  (`float32` ulp for `float32` results, `float64` ulp for `float64` results).
- An ill-conditioned row: the Go value is within the TSV row tolerance `k * eps * scale` of the Rust value.
- The rule that selects ill-conditioned rows: a row is ill-conditioned exactly when its function is one of
  `z_from_p`, `poisson_pmf`, `poisson_cdf`, `central_interval`, `cls_values`, `cls_expected_limits`, `expected_cls_limit`.
  These return a value from a root solve, an inverse of the normal tail, or terms that cancel, so a 1 ulp change in an
  intermediate value moves the result by many ulps (for example `z_from_p` near 0.5, where the result is near 0).
  Every other row is well-conditioned. Error kinds must match exactly.
The Go unit tests hold every result within each fixture row's tolerance, using the same bounds as the Rust tests.
Route O checks `|result - oracle| <= k * eps * scale`, with `eps = 2^-52` (`float64`) or `2^-23` (`float32`).
Zero scale requires exact agreement; decision rows may use one-count or one-grid-step bounds.
Route X adds the fixture's X-to-O difference. These checks do not guarantee accuracy for every input.
Products feeding a sum use `T(x*y) + z` to force rounding, preventing FMA fusion on every architecture.
Subtraction follows the same explicit-rounding rule.

## Tests

Tests replay [cases.tsv](../tests/fixtures/cases.tsv) and [cases_f32.tsv](../tests/fixtures/cases_f32.tsv)
for all 30 functions, including errors and available route X values. Property tests check identities and edge cases.
The gate does not regenerate these oracle fixtures. From the repository root, run examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

Run the full project gate from the repository root with `nice -n 10 tools/gate.sh`. Its Go steps run the following
commands; installed formatters and analyzers must pass, and `.golangci.yml` is the configuration used from `go/`:

```sh
cd go
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...  # uses .golangci.yml in this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Cross builds cover ARM64 Linux/macOS, AMD64 Windows, JavaScript/WebAssembly, and big-endian Linux s390x without cgo.
Without a C compiler the gate runs tests without the race detector; see [tools/gate.sh](../tools/gate.sh) for tool handling.

## Example

The six [examples](../go/example_test.go) use each function's first good fixture row and the first error row.
`fmt.Printf` prints 10 significant digits; Go tests check `Output` comments. `TestDocsGoHoldsTheExample`
checks both marked bodies and their combined output; `TestDocsGoNamesEveryFunction` checks the API table.
With imports `fmt` and `physstats`, compute median discovery Z for zero signal and one background event:

```go
z, err := physstats.AsimovDiscoveryZ(0.0, 1.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("Z = %.10g\n", z)
```

For error handling, import `errors`, `fmt`, `math` and `physstats`:

```go
_, err := physstats.NormalSf(math.NaN())
fmt.Printf("invalid input: %t\n", errors.Is(err, physstats.ErrInvalidInput))
var invalid *physstats.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("error: %v\n", err)
```

For a fraction, import `fmt` and `physstats`. The plain call comes first; the interval is the Wilson interval for 0 successes in 5 trials at level 0.683:

```go
ci, err := physstats.FractionIntervalWilson(0, 5, 0.683)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("fraction interval = [%.6g, %.6g]\n", ci[0], ci[1])
```

<!-- expected output of go/example_test.go -->

```text
Z = 0
invalid input: true
argument: z; reason: must not be NaN
error: invalid input z: must not be NaN
fraction interval = [0, 0.166845]
```

## Forms with uncertainty that are not in this language yet

| Function | Reason |
|---|---|
| `count_ratio_interval_u` | Rust measured exposures need a separate Go binding task. |
| `hardness_ratio_interval_u` | Rust measured exposures need a separate Go binding task. |
| `wstat_u` | Rust measured bin signals and caller workspace need a separate Go binding task. |

## Optional uncertainty

Every in-scope function also has a form that carries an uncertainty. The plain call above does not change: its
signature, its result bits and its error messages stay the same, and it needs no new argument. Read this section
only when your inputs have a standard deviation.

For a function `F`, the form `FU` takes one `Measured` value per numeric input, in the order of the plain call. The
form `FPropagate` takes a slice of values, a slice of standard deviations and an optional correlation matrix (`nil`
means independent inputs). Counts such as `n` stay plain integers and are exact. Both forms return a `Field`: the
value has the bits of the plain result, `StdDev` is the propagated standard deviation, and `Gradient` holds the
partial derivatives.

```go
// The plain call and the call with an uncertainty, side by side.
z, err := physstats.AsimovDiscoveryZ(10.0, 100.0)
f, err := physstats.AsimovDiscoveryZU(
	physstats.Measured[float64]{Value: 10, StdDev: 1},
	physstats.Exact(100.0),
)
// f.Value has the bits of z; f.StdDev is about 0.097.
```

Near a formula seam the result has a `near_limit` warning (it shows in `String` and the error is nil). An output
whose slope is not finite, or that jumps across a seam by more than 0.01 of its standard deviation, has `NaN` as
`StdDev` and a non-nil `Err`. A function with several outputs returns an error only when every output is lost.
Invalid inputs return the same `InvalidInputError` as the plain call, and a bad standard deviation or correlation
matrix returns an `UncertainError` that works with `errors.Is` and `errors.As`.

The Poisson functions, the confidence limits and `ZFromP` follow the same rule. The count `n` stays a plain integer:

```go
p, err := physstats.PoissonSf(3, 2.0)
f, err := physstats.PoissonSfU(3, physstats.Measured[float64]{Value: 2.0, StdDev: 0.1})
// f.Value has the bits of p. UpperLimitU, LowerLimitU, CentralIntervalU and ZFromPU work the same way.
```

A function with one output returns an error that matches `ErrUnavailable` when its slope is not finite.
