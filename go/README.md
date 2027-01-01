# physstats, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. The Go package `physstats` gives you this in Go.

The package has 30 functions. Each function works with `float64` and with `float32` values. The package needs no cgo and no other module.

## Install

Install it with `go get ricemath.com/phys-stats@v0.1.2`. You can also build it from a checkout of the repository.

Supported versions and platforms:

- Go 1.24 or later.
- The package uses only the Go standard library. It builds without cgo.
- The tests build the package for Linux (amd64, arm64 and s390x), macOS (arm64), Windows (amd64) and WebAssembly (`js/wasm`).

Build and test it:

```sh
git clone https://github.com/ricemath/ricemath-phys-stats.git
cd ricemath-phys-stats/go
go build ./...
go test ./...
```

To use the package in your own program, point your module at the checkout:

```sh
go mod edit -require=ricemath.com/phys-stats@v0.0.0 -replace=ricemath.com/phys-stats=/path/to/ricemath-phys-stats/go
```

Use this import line:

```go
import physstats "ricemath.com/phys-stats"
```

## Quick start

The first program gets a result: the median discovery significance for a signal of 0 and a background of 1.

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

The second program shows an error. A NaN (not a number) is not a valid input, so the call gives an error.

```go
package main

import (
	"errors"
	"fmt"
	"math"

	physstats "ricemath.com/phys-stats"
)

func main() {
	_, err := physstats.NormalSf(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, physstats.ErrInvalidInput))
	var invalid *physstats.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
argument: z; reason: must not be NaN
error: invalid input z: must not be NaN
```

## Functions

Each function returns `(value, error)`. Check the error before you use the value. The table is the index. Each name links to its section.

| Function | Arguments | Result | Section |
|---|---|---|---|
| `NormalSf` | `z` | `T` | [NormalSf](#normalsf) |
| `NormalCdf` | `z` | `T` | [NormalCdf](#normalcdf) |
| `ZFromP` | `p` | `T` | [ZFromP](#zfromp) |
| `PoissonPmf` | `n, mu` | `T` | [PoissonPmf](#poissonpmf) |
| `PoissonCdf` | `n, mu` | `T` | [PoissonCdf](#poissoncdf) |
| `PoissonSf` | `n, mu` | `T` | [PoissonSf](#poissonsf) |
| `UpperLimit` | `n, cl` | `T` | [UpperLimit](#upperlimit) |
| `LowerLimit` | `n, cl` | `T` | [LowerLimit](#lowerlimit) |
| `CentralInterval` | `n, cl` | `[2]T` | [CentralInterval](#centralinterval) |
| `AsimovDiscoveryZ` | `s, b` | `T` | [AsimovDiscoveryZ](#asimovdiscoveryz) |
| `AsimovDiscoveryZUnc` | `s, b, sigmaB` | `T` | [AsimovDiscoveryZUnc](#asimovdiscoveryzunc) |
| `AsimovExclusionZ` | `s, b` | `T` | [AsimovExclusionZ](#asimovexclusionz) |
| `DiscoveryPValue` | `n, b` | `[2]T` | [DiscoveryPValue](#discoverypvalue) |
| `LrDiscoveryZ` | `n, b` | `T` | [LrDiscoveryZ](#lrdiscoveryz) |
| `DiscoveryCount` | `b, z` | `uint32` | [DiscoveryCount](#discoverycount) |
| `ClsValues` | `n, s, b` | `[3]T` | [ClsValues](#clsvalues) |
| `ClsUpperLimit` | `n, b, cl` | `T` | [ClsUpperLimit](#clsupperlimit) |
| `ClsExpectedLimits` | `b, cl` | `[5]T` | [ClsExpectedLimits](#clsexpectedlimits) |
| `FcAcceptance` | `mu, b, cl` | `[2]uint32` | [FcAcceptance](#fcacceptance) |
| `FcInterval` | `n, b, cl, step, muMax` | `[2]T` | [FcInterval](#fcinterval) |
| `PValueFromQ` | `q` | `[2]T` | [PValueFromQ](#pvaluefromq) |
| `PValueQTilde` | `q, muOverSigma` | `[2]T` | [PValueQTilde](#pvalueqtilde) |
| `ClsFromQ` | `q, qAsimov` | `T` | [ClsFromQ](#clsfromq) |
| `ExpectedClsLimit` | `sigma, cl, nSigma` | `T` | [ExpectedClsLimit](#expectedclslimit) |
| `LiMaZ` | `nOn, nOff, alpha` | `T` | [LiMaZ](#limaz) |
| `OnoffProfileB` | `nOn, nOff, tau, s` | `T` | [OnoffProfileB](#onoffprofileb) |
| `OnoffQ` | `nOn, nOff, tau, s` | `T` | [OnoffQ](#onoffq) |
| `GrossVitellsPGlobal` | `q, nRef, qRef` | `T` | [GrossVitellsPGlobal](#grossvitellspglobal) |
| `TrialsFactor` | `q, nRef, qRef` | `T` | [TrialsFactor](#trialsfactor) |
| `SidakPGlobal` | `pLocal, trials` | `T` | [SidakPGlobal](#sidakpglobal) |

### `NormalSf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:** `NormalSf(z)`. Signature: `func NormalSf[T Float](z T) (T, error)`. Single precision: pass `float32` values, for example `NormalSf[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `T` | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN (not a number). |

- **Result:** Type: `T`. The upper-tail probability, from 0 to 1.
- **Errors:** `z` is NaN (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.NormalSf(1.96)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.02499789515
  ```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `NormalCdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** `NormalCdf(z)`. Signature: `func NormalCdf[T Float](z T) (T, error)`. Single precision: pass `float32` values, for example `NormalCdf[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `T` | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN. |

- **Result:** Type: `T`. The lower-tail probability, from 0 to 1.
- **Errors:** `z` is NaN (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.NormalCdf(1.96)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.9750021049
  ```

- **Method:** It uses the error function.

### `ZFromP`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** `ZFromP(p)`. Signature: `func ZFromP[T Float](p T) (T, error)`. Single precision: pass `float32` values, for example `ZFromP[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | none | the p-value (a probability) | At least the smallest normal number of the type, and below 1. |

- **Result:** Type: `T`. The significance `z`, in standard deviations.
- **Errors:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ZFromP(0.025)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.959963985
  ```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `PoissonPmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `PoissonPmf(n, mu)`. Signature: `func PoissonPmf[T Float](n uint32, mu T) (T, error)`. Single precision: pass `float32` values, for example `PoissonPmf[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `T` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: `T`. The probability of exactly `n` events, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.PoissonPmf(3, 2.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.2137630172
  ```

- **Method:** It works in logarithms, so large counts do not overflow.

### `PoissonCdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `PoissonCdf(n, mu)`. Signature: `func PoissonCdf[T Float](n uint32, mu T) (T, error)`. Single precision: pass `float32` values, for example `PoissonCdf[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `T` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: `T`. The probability of `n` events or fewer, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.PoissonCdf(3, 2.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.7575761331
  ```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `PoissonSf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `PoissonSf(n, mu)`. Signature: `func PoissonSf[T Float](n uint32, mu T) (T, error)`. Single precision: pass `float32` values, for example `PoissonSf[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `T` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: `T`. The probability of `n` events or more, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.PoissonSf(3, 2.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.4561868841
  ```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

### `UpperLimit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** `UpperLimit(n, cl)`. Signature: `func UpperLimit[T Float](n uint32, cl T) (T, error)`. Single precision: pass `float32` values, for example `UpperLimit[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `T`. The upper limit of the mean, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.UpperLimit(3, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  6.680783068
  ```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `LowerLimit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** `LowerLimit(n, cl)`. Signature: `func LowerLimit[T Float](n uint32, cl T) (T, error)`. Single precision: pass `float32` values, for example `LowerLimit[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `T`. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.LowerLimit(3, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.102065328
  ```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `CentralInterval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** `CentralInterval(n, cl)`. Signature: `func CentralInterval[T Float](n uint32, cl T) ([2]T, error)`. Single precision: pass `float32` values, for example `CentralInterval[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `[2]T`. A pair `[low, high]` of expected counts.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.CentralInterval(3, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [0.8176914472 7.753656528]
  ```

- **Method:** It puts half of the missing probability in each tail.

### `AsimovDiscoveryZ`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** `AsimovDiscoveryZ(s, b)`. Signature: `func AsimovDiscoveryZ[T Float](s, b T) (T, error)`. Single precision: pass `float32` values, for example `AsimovDiscoveryZ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `T` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `T` | none | the expected background count | A finite number above 0. |

- **Result:** Type: `T`. The expected discovery significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or `s / b` is not finite. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.AsimovDiscoveryZ(5.0, 10.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.471038152
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `AsimovDiscoveryZUnc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** `AsimovDiscoveryZUnc(s, b, sigmaB)`. Signature: `func AsimovDiscoveryZUnc[T Float](s, b, sigmaB T) (T, error)`. Single precision: pass `float32` values, for example `AsimovDiscoveryZUnc[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `T` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `T` | none | the expected background count | A finite number above 0. |
  | `sigmaB` | `T` | none | the uncertainty of the background count | A finite number, 0 or more. |

- **Result:** Type: `T`. The expected discovery significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.AsimovDiscoveryZUnc(5.0, 10.0, 2.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.217144952
  ```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `AsimovExclusionZ`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** `AsimovExclusionZ(s, b)`. Signature: `func AsimovExclusionZ[T Float](s, b T) (T, error)`. Single precision: pass `float32` values, for example `AsimovExclusionZ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `T` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `T` | none | the expected background count | A finite number above 0. |

- **Result:** Type: `T`. The expected exclusion significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or `s / b` is not finite. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.AsimovExclusionZ(5.0, 10.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.375026486
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `DiscoveryPValue`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** `DiscoveryPValue(n, b)`. Signature: `func DiscoveryPValue[T Float](n uint32, b T) ([2]T, error)`. Single precision: pass `float32` values, for example `DiscoveryPValue[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 1 to 1,000,000. |
  | `b` | `T` | none | the expected background count | A finite number above 0, up to 10,000,000. |

- **Result:** Type: `[2]T`. A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the p-value is too small for the type or is not below 1 (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.DiscoveryPValue(15, 10.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [0.08345847293 1.38217835]
  ```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `LrDiscoveryZ`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** `LrDiscoveryZ(n, b)`. Signature: `func LrDiscoveryZ[T Float](n uint32, b T) (T, error)`. Single precision: pass `float32` values, for example `LrDiscoveryZ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `T` | none | the expected background count | A finite number above 0, up to 10,000,000. |

- **Result:** Type: `T`. The significance in standard deviations. It is negative when `n` is below `b`.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.LrDiscoveryZ(15, 10.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.471038152
  ```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `DiscoveryCount`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** `DiscoveryCount(b, z)`. Signature: `func DiscoveryCount[T Float](b, z T) (uint32, error)`. Single precision: pass `float32` values, for example `DiscoveryCount[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `T` | none | the expected background count | A finite number above 0, up to 10,000,000. |
  | `z` | `T` | standard deviations | the significance you want, in standard deviations | A finite number above 0. |

- **Result:** Type: `uint32`. The smallest whole count that reaches the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the count would pass 1,000,000 (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.DiscoveryCount(10.0, 3.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%d\n", result)
  ```

  ```text
  22
  ```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `ClsValues`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** `ClsValues(n, s, b)`. Signature: `func ClsValues[T Float](n uint32, s, b T) ([3]T, error)`. Single precision: pass `float32` values, for example `ClsValues[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `s` | `T` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `T` | expected count | the expected background count | A finite number from 0 to 10,000,000. |

- **Result:** Type: `[3]T`. Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or `CLb` is too small for the type (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ClsValues(3, 5.0, 2.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [0.08176541624 0.8571234605 0.09539514436]
  ```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `ClsUpperLimit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** `ClsUpperLimit(n, b, cl)`. Signature: `func ClsUpperLimit[T Float](n uint32, b, cl T) (T, error)`. Single precision: pass `float32` values, for example `ClsUpperLimit[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `T` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `T`. The upper limit of the signal, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the search for the root fails (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ClsUpperLimit(3, 2.0, 0.95)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  5.983455509
  ```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `ClsExpectedLimits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** `ClsExpectedLimits(b, cl)`. Signature: `func ClsExpectedLimits[T Float](b, cl T) ([5]T, error)`. Single precision: pass `float32` values, for example `ClsExpectedLimits[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `T` | none | the expected background count | A finite number above 0, up to 10,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `[5]T`. Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or a quantile count passes 1,000,000 or the root search fails (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ClsExpectedLimits(2.0, 0.95)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [2.995732274 3.816460305 4.823656534 5.983455509 8.54172183]
  ```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `FcAcceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** `FcAcceptance(mu, b, cl)`. Signature: `func FcAcceptance[T Float](mu, b, cl T) ([2]uint32, error)`. Single precision: pass `float32` values, for example `FcAcceptance[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `T` | expected count | the signal mean you test | A finite number from 0 to 10,000,000. |
  | `b` | `T` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: `[2]uint32`. A pair `[low, high]` of whole counts. Counts between them are accepted.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). The sum `mu + b` must also be at most 10,000,000. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.FcAcceptance(2.0, 1.0, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%d\n", result)
  ```

  ```text
  [1 6]
  ```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `FcInterval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** `FcInterval(n, b, cl, step, muMax)`. Signature: `func FcInterval[T Float](n uint32, b, cl, step, muMax T) ([2]T, error)`. Single precision: pass `float32` values, for example `FcInterval[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `T` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |
  | `step` | `T` | none | the spacing of the signal values to try | A finite number above 0. |
  | `muMax` | `T` | none | the largest signal value to try | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000. |

- **Result:** Type: `[2]T`. A pair `[low, high]` of signal values on the grid.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.FcInterval(3, 1.0, 0.9, 0.01, 15.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [0.11 6.42]
  ```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `PValueFromQ`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** `PValueFromQ(q)`. Signature: `func PValueFromQ[T Float](q T) ([2]T, error)`. Single precision: pass `float32` values, for example `PValueFromQ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | none | the test statistic | A finite number, 0 or more. |

- **Result:** Type: `[2]T`. A pair `[p, z]`: the p-value and the significance in standard deviations. Index 0 is the p-value. Index 1 is the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.PValueFromQ(9.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [0.001349898032 3]
  ```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `PValueQTilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** `PValueQTilde(q, muOverSigma)`. Signature: `func PValueQTilde[T Float](q, muOverSigma T) ([2]T, error)`. Single precision: pass `float32` values, for example `PValueQTilde[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | none | the test statistic | A finite number, 0 or more. |
  | `muOverSigma` | `T` | none | the tested signal divided by its spread | A finite number above 0. |

- **Result:** Type: `[2]T`. A pair `[p, z]`: the p-value and the significance in standard deviations. Index 0 is the p-value. Index 1 is the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.PValueQTilde(9.0, 1.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  [8.84172852e-05 3.75]
  ```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `ClsFromQ`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** `ClsFromQ(q, qAsimov)`. Signature: `func ClsFromQ[T Float](q, qAsimov T) (T, error)`. Single precision: pass `float32` values, for example `ClsFromQ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | none | the test statistic of the data | A finite number, 0 or more. |
  | `qAsimov` | `T` | none | the test statistic of the Asimov data | A finite number, 0 or more. |

- **Result:** Type: `T`. CLs, a number from 0 to 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ClsFromQ(4.0, 6.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.03378092986
  ```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `ExpectedClsLimit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** `ExpectedClsLimit(sigma, cl, nSigma)`. Signature: `func ExpectedClsLimit[T Float](sigma, cl, nSigma T) (T, error)`. Single precision: pass `float32` values, for example `ExpectedClsLimit[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `T` | none | the spread of the signal estimate | A finite number above 0. |
  | `cl` | `T` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |
  | `nSigma` | `T` | standard deviations | the band, in standard deviations from the median (0 is the median) | A finite number. |

- **Result:** Type: `T`. The expected limit, in the unit of `sigma`.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the p-value is outside the normal range (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.ExpectedClsLimit(1.0, 0.95, 0.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.959963985
  ```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `LiMaZ`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** `LiMaZ(nOn, nOff, alpha)`. Signature: `func LiMaZ[T Float](nOn, nOff uint32, alpha T) (T, error)`. Single precision: pass `float32` values, for example `LiMaZ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `uint32` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `nOff` | `uint32` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `alpha` | `T` | none | the ratio of the exposure of the signal region to that of the control region | A finite number above 0. |

- **Result:** Type: `T`. The significance in standard deviations. It is 0 when both counts are 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.LiMaZ(30, 100, 0.2)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  1.875313971
  ```

- **Method:** It uses the signed square root of the likelihood ratio, as Li and Ma describe.

### `OnoffProfileB`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** `OnoffProfileB(nOn, nOff, tau, s)`. Signature: `func OnoffProfileB[T Float](nOn, nOff uint32, tau, s T) (T, error)`. Single precision: pass `float32` values, for example `OnoffProfileB[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `uint32` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `nOff` | `uint32` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `T` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `s` | `T` | none | the fixed signal count | A finite number, 0 or more. |

- **Result:** Type: `T`. The fitted background in the signal region, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the result is not finite (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.OnoffProfileB(30, 100, 5.0, 8.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  20.25077638
  ```

- **Method:** It solves a quadratic equation in closed form.

### `OnoffQ`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** `OnoffQ(nOn, nOff, tau, s)`. Signature: `func OnoffQ[T Float](nOn, nOff uint32, tau, s T) (T, error)`. Single precision: pass `float32` values, for example `OnoffQ[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `uint32` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `nOff` | `uint32` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `T` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `s` | `T` | none | the signal count to test | A finite number, 0 or more. |

- **Result:** Type: `T`. The test statistic `q`, 0 or more.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the result is not finite (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.OnoffQ(30, 100, 5.0, 8.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.1217312748
  ```

- **Method:** It compares the likelihood at the fitted background with the best fit.

### `OnoffPBi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** `OnoffPBi(nOn, nOff, tau)`. Signature: `func OnoffPBi[T Float](nOn, nOff uint32, tau T) (T, error)`. Single precision: pass `float32` values, for example `OnoffPBi[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `uint32` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `nOff` | `uint32` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `T` | none | the ratio of the exposure of the control region to that of the signal region | A finite number above 0. |

- **Result:** Type: `T`. The exact binomial p-value, from 0 to 1. It is 1 when `nOn` is 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.OnoffPBi(10, 3, 0.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.3224240007
  ```

- **Method:** It is the regularised incomplete beta function of `1/(1+tau)` with shape `nOn` and `1+nOff`.

### `OnoffZBi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** `OnoffZBi(nOn, nOff, tau)`. Signature: `func OnoffZBi[T Float](nOn, nOff uint32, tau T) (T, error)`. Single precision: pass `float32` values, for example `OnoffZBi[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `uint32` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `nOff` | `uint32` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `T` | none | the ratio of the exposure of the control region to that of the signal region | A finite number above 0. |

- **Result:** Type: `T`. The significance in standard deviations. It is negative for a deficit.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`), or no value exists (it gives a `*physstats.NoValueError`; test it with `errors.Is(err, physstats.ErrNoValue)`). `NoValueError` means `nOn` is 0 or the smaller tail is below the smallest normal number. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.OnoffZBi(10, 3, 0.5)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.4609311514
  ```

- **Method:** It converts the smaller tail of `OnoffPBi` with the inverse normal tail.

### `FcGaussAcceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** `FcGaussAcceptance(m, cl)`. Signature: `func FcGaussAcceptance[T Float](m, cl T) ([2]T, error)`. Single precision: pass `float32` values, for example `FcGaussAcceptance[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `T` | standard deviations | the true mean | A finite number, 0 or more. |
  | `cl` | `T` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: `[2]T`. The lower and upper end of the acceptance interval of the measurement, in standard deviations. The lower end is minus infinity for `m` of 0 and `cl` of 0.5 or more.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`), or no value exists (it gives a `*physstats.NoValueError`; test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.FcGaussAcceptance(1.0, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", result[0], result[1])
  ```

  ```text
  -0.7312508088 2.569235998
  ```

- **Method:** It ranks the measurements by the likelihood ratio and finds the ends that cover `cl`.

### `FcGaussInterval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** `FcGaussInterval(x, cl)`. Signature: `func FcGaussInterval[T Float](x, cl T) ([2]T, error)`. Single precision: pass `float32` values, for example `FcGaussInterval[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | standard deviations | the measurement | A finite number. |
  | `cl` | `T` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: `[2]T`. The lower and upper end of the confidence interval of the mean, in standard deviations. The mean cannot be below 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`), or no value exists (it gives a `*physstats.NoValueError`; test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.FcGaussInterval(1.0, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", result[0], result[1])
  ```

  ```text
  0 2.644853627
  ```

- **Method:** It inverts the acceptance intervals of `FcGaussAcceptance` by bisection.

### `FcGaussIntervalSigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** `FcGaussIntervalSigma(x, sigma, cl)`. Signature: `func FcGaussIntervalSigma[T Float](x, sigma, cl T) ([2]T, error)`. Single precision: pass `float32` values, for example `FcGaussIntervalSigma[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | any | the measurement | A finite number. |
  | `sigma` | `T` | the unit of `x` | the standard deviation | A finite number above 0. |
  | `cl` | `T` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: `[2]T`. The interval of the mean, in the unit of `x`.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`), or no value exists (it gives a `*physstats.NoValueError`; test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.FcGaussIntervalSigma(2.0, 2.0, 0.9)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", result[0], result[1])
  ```

  ```text
  0 5.289707254
  ```

- **Method:** It scales `x` by `sigma`, calls `FcGaussInterval` and scales the result back.

### `CountRatioInterval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:** `CountRatioInterval(a, b, exposureA, exposureB, cl, method)`. Signature: `func CountRatioInterval[T Float](a, b uint32, exposureA, exposureB, cl T, method RatioMethod[T]) (low, high T, hasHigh bool, err error)`. Single precision: pass `float32` values, for example `CountRatioInterval[float32](...)`. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a`, `b` | `uint32` | counts | the two counts | Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error. |
  | `exposureA`, `exposureB` | `T` | one unit for both | the exposure of each count | A finite number above 0. |
  | `cl` | `T` | none | the central confidence level | A finite number above 0 and below 1. |
  | `method` | `RatioMethod[T]` | none | `Kind` is `RatioExact`, `RatioWilson` or `RatioBayes`; `PriorA` and `PriorB` are the prior of `RatioBayes` | Priors from above 0 to 1,000,000. |

- **Result:** `low` and `high` for `(a / exposureA) / (b / exposureB)`. The upper limit can be absent (for example `b = 0` with `RatioExact` or `RatioWilson`). Then `hasHigh` is `false` and `high` is 0: do not read `high` as a number. Check `hasHigh` first.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`).
- **Example:**

  ```go
  low, high, hasHigh, err := physstats.CountRatioInterval(5, 2, 1.0, 1.0, 0.9, physstats.RatioMethod[float64]{Kind: physstats.RatioExact})
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g %.10g %v\n", low, high, hasHigh)
  ```

  ```text
  0.5180529195 17.73518733 true
  ```

- **Method:** Given `a + b`, the count `a` is binomial. It takes the limits of the fraction from `FractionIntervalExact`, `FractionIntervalWilson` or `FractionIntervalBayes` and maps them to the ratio. The background is not subtracted.

### `HardnessRatioInterval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:** `HardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method)`. Signature: `func HardnessRatioInterval[T Float](hard, soft uint32, exposureHard, exposureSoft, cl T, method RatioMethod[T]) ([2]T, error)`. Single precision: pass `float32` values, for example `HardnessRatioInterval[float32](...)`. Counts stay `uint32`.
- **Inputs:** as for `CountRatioInterval`, with `hard` and `soft` as the two counts.
- **Result:** Type: `[2]T`. The lower and upper limit, from -1 to 1. A rate ratio with no upper limit (`hasHigh` false in `CountRatioInterval`) gives the upper limit 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`).
- **Example:**

  ```go
  result, err := physstats.HardnessRatioInterval(5, 2, 1.0, 1.0, 0.9, physstats.RatioMethod[float64]{Kind: physstats.RatioExact})
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g %.10g\n", result[0], result[1])
  ```

  ```text
  -0.3174771277 0.8932489991
  ```

- **Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`.

### `GrossVitellsPGlobal`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** `GrossVitellsPGlobal(q, nRef, qRef)`. Signature: `func GrossVitellsPGlobal[T Float](q, nRef, qRef T) (T, error)`. Single precision: pass `float32` values, for example `GrossVitellsPGlobal[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | none | the test statistic of the peak | A finite number, 0 or more. |
  | `nRef` | `T` | none | the expected number of up-crossings at the level `q_ref` | A finite number, 0 or more. |
  | `qRef` | `T` | none | the reference level | A finite number, 0 or more. |

- **Result:** Type: `T`. The global p-value bound. It is not cut at 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the result is not finite (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.GrossVitellsPGlobal(9.0, 2.0, 1.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.03798117581
  ```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `TrialsFactor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** `TrialsFactor(q, nRef, qRef)`. Signature: `func TrialsFactor[T Float](q, nRef, qRef T) (T, error)`. Single precision: pass `float32` values, for example `TrialsFactor[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `T` | none | the test statistic of the peak | A finite number, 0 or more. |
  | `nRef` | `T` | none | the expected number of up-crossings at the level `q_ref` | A finite number, 0 or more. |
  | `qRef` | `T` | none | the reference level | A finite number, 0 or more. |

- **Result:** Type: `T`. The ratio of the global p-value to the local p-value.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`), or the local p-value is too small for the type (it gives a `*physstats.NoValueError`. Test it with `errors.Is(err, physstats.ErrNoValue)`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.TrialsFactor(9.0, 2.0, 1.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  28.1363295
  ```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `SidakPGlobal`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** `SidakPGlobal(pLocal, trials)`. Signature: `func SidakPGlobal[T Float](pLocal, trials T) (T, error)`. Single precision: pass `float32` values, for example `SidakPGlobal[float32](...)`. Then `T` is `float32` and so is the result. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pLocal` | `T` | none | the local p-value | A finite number from 0 to 1. |
  | `trials` | `T` | none | the number of independent trials | A finite number, 1 or more. |

- **Result:** Type: `T`. The global p-value, from 0 to 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an `*physstats.InvalidInputError`. Test it with `errors.Is(err, physstats.ErrInvalidInput)`. `errors.As` gives `Name` and `Reason`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```go
  result, err := physstats.SidakPGlobal(0.01, 5.0)
  if err != nil {
  	fmt.Println(err)
  	return
  }
  fmt.Printf("%.10g\n", result)
  ```

  ```text
  0.0490099501
  ```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

## Errors

Each function returns a value and an `error`. When the input is not valid, the value is the zero value and the error is not `nil`. There are two kinds of error:

- `*physstats.InvalidInputError` says that an argument is outside its limits. Its field `Name` is the first bad argument. Its field `Reason` says why.
- `*physstats.NoValueError` says that the arguments are valid but have no usable result. Its field `Reason` says why.

To find the kind, use `errors.Is`. It also works for an error that you wrapped with `fmt.Errorf("context: %w", err)`:

- `errors.Is(err, physstats.ErrInvalidInput)` is true for an invalid input.
- `errors.Is(err, physstats.ErrNoValue)` is true for a result that does not exist.

To read the fields, use `errors.As` with a `*physstats.InvalidInputError` or a `*physstats.NoValueError`. The second program in the Quick start shows both calls. The error text has this form:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Number types

- `Float` is the constraint `~float32 | ~float64`. Each function takes values of one type `T` and returns results of type `T`. A named type that is based on `float32` or `float64` also works.
- Counts have the type `uint32`. A count is 0 to 1,000,000. An expected mean is up to 10,000,000.
- A result with more than one value is a fixed-size array: `[2]T`, `[3]T` or `[5]T`. The functions `FcAcceptance` gives `[2]uint32`.
- For single precision, give `float32` values. The package computes in `float64` and rounds the result to `float32`.
- A Go constant such as `1.0` gets the type `float64`. Write `float32(1.0)` or `NormalSf[float32](1.0)` for single precision.

```go
z, err := physstats.NormalSf(float32(1.96))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%T %.7g\n", z, z)
```

```text
float32 0.02499789
```

## Accuracy

The tests compare the Go results with results of the Rust library and with values from a high-precision reference. The Go results are not bit-for-bit equal to the Rust results, because the Go `math` package is not the same code as the Rust `libm` code.

- For most functions, a Go result is at most 1 ulp (the last digit of the number) from the Rust result, in the type of the result.
- For seven functions the result comes from a root solve, an inverse of the normal tail, or a sum of terms that cancel: `ZFromP`, `PoissonPmf`, `PoissonCdf`, `CentralInterval`, `ClsValues`, `ClsExpectedLimits` and `ExpectedClsLimit`. A tiny change in an inner value can move the result by more than 1 ulp. The tests hold these results to the stated tolerance of each test row.
- The tests do not guarantee the accuracy for every input.

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
Not in this language: onoff_profile_b_batch, batch_kernel, beta_cdf, beta_quantile, cash, cstat, cstat_expected, wstat, fraction_interval_bayes, fraction_interval_exact, fraction_interval_wilson, fraction_median_bayes

## Numbers with an uncertainty

Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) when an input is a measured number with a standard deviation (`std_dev`). Plain calls do not change.

## Forms with uncertainty that are not in this language yet

| Rust function | Reason |
| --- | --- |
| `beta_cdf_u` | Not exported; the Go form comes with its own task. |
| `beta_quantile_u` | Not exported; the Go form comes with its own task. |
| `fc_gauss_acceptance_u` | Not exported; the Go form comes with its own task. |
| `fc_gauss_interval_u` | Not exported; the Go form comes with its own task. |
| `fc_gauss_interval_sigma_u` | Not exported; the Go form comes with its own task. |
| `fraction_interval_bayes_u` | Not exported; the Go form comes with its own task. |
| `fraction_median_bayes_u` | Not exported; the Go form comes with its own task. |
| `fraction_interval_exact_u` | Not exported; the Go form comes with its own task. |
| `fraction_interval_wilson_u` | Not exported; the Go form comes with its own task. |
| `onoff_p_bi_u` | Not exported; the Go form comes with its own task. |
| `onoff_z_bi_u` | Not exported; the Go form comes with its own task. |

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. These are the changes that a Go user can see.

- **Released.** Install it with `go get ricemath.com/phys-stats@v0.1.2`. You can also build it from a checkout, as the Install section shows.
- **Unreleased.** This page has a plain-language section for each function. `CountRatioInterval` and `HardnessRatioInterval` give limits for the ratio of two counts and for the hardness ratio. An upper limit that does not exist shows as `hasHigh` false, not as a number.

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Technical notes

This part is for people who maintain the package.

- The module path is `ricemath.com/phys-stats`. The package name is `physstats`. A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no promise of stability.
- The Go code follows the steps of the Rust code. Go computes `float32` transcendental functions in `float64` and rounds the result. Products that feed a sum use `T(x*y) + z` to stop fused multiply-add on every architecture.
- Owner decision of 2026-12-10: a Go result may differ from the Rust result by at most 1 ulp, in the precision of that result. The test `d5_cross_binding_bit_equality` in `tests/sverif.rs` holds this rule. A value 1 ulp away passes. A value 2 ulp away fails.
- Rows that name a root solve, an inverse normal tail or a cancelling sum are held to the tolerance `k * eps * scale` of the test row, with `eps = 2^-52` (`float64`) or `2^-23` (`float32`). A zero scale needs exact equality.
- Run the page and example checks from `go/`: `go test -race -run 'Example|Docs' -v ./...`. The test `TestDocsReadmeFunctionExamples` runs every Go block of this page that has a text block after it, and compares the printed output with that text block.
- The gate builds the package for the platforms in the Install section, and runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint` with the file `go/.golangci.yml`.
- The maintainer document is [docs/go.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
