# Go package physstats

## Status

The pure Go port covers every public numerical function of the Rust crate.
It is not published.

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

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-phys-stats-rust/go`; the package name is `physstats`.
The package uses the standard library only: no third-party module, cgo or Rust
library is needed.

Nothing is published. Clone the repository, then add a local `replace` line to
your application's `go.mod`, adjusting the relative path to the clone:

```go
require github.com/ricemath/ricemath-phys-stats-rust/go v0.0.0

replace github.com/ricemath/ricemath-phys-stats-rust/go => ../ricemath-phys-stats-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-phys-stats-rust/go"
```

## API

Every numerical function returns `(value, error)`; check the error before using
the value. The type set `Float` is `~float32 | ~float64`, supporting `float32`,
`float64` and named types with either underlying type. Select precision with a
typed argument, for example `NormalSf(float32(3))`, or an explicit type argument,
for example `NormalSf[float64](3)`.

Counts use `uint32` and are limited to 1,000,000; Poisson mean inputs checked as
means are limited to 10,000,000 expected events. Function domains and input
validation order are in the [Go doc comments](../go/) and [Rust specs](../spec/).
All quantities are dimensionless event numbers or ratios. A significance `Z` is
in Gaussian standard deviations, with one-sided `p = 1 - Phi(Z)`. Confidence
levels are in `(0, 1)`. `ExpectedClsLimit` returns the same units as its `sigma`
argument. Array output components retain the Rust order.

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
| `onoff_profile_b` | `OnoffProfileB` | Profiled on-region background, expected events |
| `onoff_q` | `OnoffQ` | Profile likelihood statistic q(s), dimensionless |
| `gross_vitells_p_global` | `GrossVitellsPGlobal` | Global p-value bound, dimensionless; not clipped to one |
| `trials_factor` | `TrialsFactor` | Global/local tail ratio, dimensionless |
| `sidak_p_global` | `SidakPGlobal` | Global probability for independent trials |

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

`Version` is the corresponding Rust crate version. Rust's `MAX_COUNT` and
`MAX_MEAN` have no exported Go constants; the same limits are checked internally.

## Errors

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use `errors.Is(err,
physstats.ErrInvalidInput)` or `errors.Is(err, physstats.ErrNoValue)` to classify
an error, including one wrapped with `fmt.Errorf("context: %w", err)`.

Use `errors.As` with a `*physstats.InvalidInputError` to read its `Name` and
`Reason` fields, or a `*physstats.NoValueError` to read its `Reason`.
Invalid input identifies the first argument outside its domain. No value means
valid inputs cannot yield a usable result or a search passes its bounds.

The concrete Go error texts match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

The checked error example below shows the first error row of `cases.tsv`:
`normal_sf` with NaN returns `InvalidInput:z`.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes the
`float32` transcendental operations in `float64` before rounding to `float32`.
A Go result can therefore differ from a Rust result in the last bits; results
are not bit-identical to Rust.

The Go tests hold every result within each fixture row's tolerance, using the
same bounds as the Rust tests. For route O these are
`|result - oracle| <= k * eps * scale`, with `eps = 2^-52` for `float64` and
`eps = 2^-23` for `float32`. A zero scale requires exact agreement. Decision
rows may instead use the fixture's one-count or one-grid-step bound. Route X
uses the same bound plus the fixture's difference between X and O.
These are per-row checks, not an accuracy guarantee for all possible inputs.

Products that feed a sum are written `T(x*y) + z` to force rounding to `T`, so
no architecture fuses the product and sum into an FMA. Subtraction follows the
same explicit-rounding rule.

## Tests

The Go tests replay [cases.tsv](../tests/fixtures/cases.tsv) and
[cases_f32.tsv](../tests/fixtures/cases_f32.tsv) for all 30 functions, including
expected errors and available independent route X values. Property tests check
identities and edge cases. The fixtures come from the repository oracle; they
are not regenerated by the gate.

From the repository root, run the focused examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

Run the full project gate from the repository root with
`nice -n 10 tools/gate.sh`. Its Go steps run the following commands; installed
formatters and analyzers must pass, and `.golangci.yml` is the configuration
used from `go/`:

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

The cross builds cover ARM64 Linux and macOS, AMD64 Windows, JavaScript with
WebAssembly, and big-endian Linux s390x. They build the package without cgo.
The race detector needs a C compiler; when it is absent the gate runs the Go
tests without the race detector. See [tools/gate.sh](../tools/gate.sh) for the
complete checks and tool availability handling.

## Example

The five examples in [go/example_test.go](../go/example_test.go) use the first
good fixture row for each function and the first error row for error handling.
They print values to 10 significant digits with `fmt.Printf`; Go's example
tests check their `Output` comments. The two marked bodies below are checked
against this document by `TestDocsGoHoldsTheExample`; the function table is
checked by `TestDocsGoNamesEveryFunction`.

With the imports `fmt` and `physstats`, the first body computes the median discovery significance
for zero expected signal events and one expected background event:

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

The two bodies print the following output, in order:

<!-- expected output of go/example_test.go -->

```text
Z = 0
invalid input: true
argument: z; reason: must not be NaN
error: invalid input z: must not be NaN
```
