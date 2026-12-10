# physstats

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/phys-stats.svg)](https://pkg.go.dev/ricemath.com/phys-stats)

The package `physstats` calculates statistics of counting experiments in physics: normal and Poisson probabilities, limits, significances, CLs values, Feldman-Cousins intervals and look-elsewhere corrections. It is a port of the Rust crate `ricemath-phys-stats` of the same repository.

## Install

```sh
go get ricemath.com/phys-stats@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	physstats "ricemath.com/phys-stats"
)

func main() {
	z, err := physstats.AsimovDiscoveryZ(0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Z = %.10g\n", z)
}
```

```text
Z = 0
```

## Functions

| Go function | Value |
|---|---|
| `NormalSf` | Upper-tail probability Q(z) |
| `NormalCdf` | Lower-tail probability Phi(z) |
| `ZFromP` | One-sided Z |
| `PoissonPmf` | Probability P(N = n) |
| `PoissonCdf` | Probability P(N <= n) |
| `PoissonSf` | Probability P(N >= n) |
| `UpperLimit` | Upper Poisson mean |
| `LowerLimit` | Lower Poisson mean |
| `CentralInterval` | Central interval of means |
| `AsimovDiscoveryZ` | Median discovery Z |
| `AsimovDiscoveryZUnc` | Median discovery Z with background uncertainty |
| `AsimovExclusionZ` | Median exclusion Z |
| `DiscoveryPValue` | p-value and Z of a count |
| `LrDiscoveryZ` | Signed likelihood-ratio Z |
| `DiscoveryCount` | Smallest discovery count |
| `ClsValues` | CLs+b, CLb and CLs |
| `ClsUpperLimit` | Signal upper limit |
| `ClsExpectedLimits` | Five expected signal limits |
| `FcAcceptance` | Feldman-Cousins acceptance interval of counts |
| `FcInterval` | Feldman-Cousins interval of signal means |
| `PValueFromQ` | p-value and Z from q |
| `PValueQTilde` | Boundary-adjusted p-value and Z |
| `ClsFromQ` | Asymptotic CLs |
| `ExpectedClsLimit` | Expected upper limit |
| `LiMaZ` | Signed on/off Z |
| `OnoffProfileB` | Profiled on-region background |
| `OnoffQ` | Profile likelihood statistic q(s) |
| `GrossVitellsPGlobal` | Global p-value bound |
| `TrialsFactor` | Global/local tail ratio |
| `SidakPGlobal` | Global probability for independent trials |
| `Float` | Constraint `~float32 \| ~float64` |
| `InvalidInputError`, `NoValueError` | Error types |

## Errors

Each function returns `(value, error)`. Check the error before you use the value. `InvalidInputError` names the first invalid argument. `NoValueError` says that valid input gives no usable result. Use `errors.Is(err, physstats.ErrInvalidInput)` or `errors.Is(err, physstats.ErrNoValue)` to find the kind. The texts match the Rust `Display` text.

## Accuracy

The Go tests hold every result within the tolerance of each fixture row. The fixtures come from the oracle of this repository. Go results are not bit-identical to the Rust results, because the `math` package differs from `libm`. The checks do not guarantee accuracy for every input.

## Versions

Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/phys-stats
- https://github.com/ricemath/ricemath-phys-stats/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
