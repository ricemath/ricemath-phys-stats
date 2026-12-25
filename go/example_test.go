package physstats_test

import (
	"errors"
	"fmt"
	"math"

	physstats "ricemath.com/phys-stats"
)

func ExampleAsimovDiscoveryZ() {
	// docs:start
	z, err := physstats.AsimovDiscoveryZ(0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Z = %.10g\n", z)
	// docs:end

	// Output:
	// Z = 0
}

func ExampleNormalSf() {
	p, err := physstats.NormalSf(-38.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Q(-38) = %.10g\n", p)
	// Output:
	// Q(-38) = 1
}

func ExampleGrossVitellsPGlobal() {
	p, err := physstats.GrossVitellsPGlobal(0.0, 0.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("global p bound = %.10g\n", p)
	// Output:
	// global p bound = 0.5
}

func ExamplePoissonPmf() {
	p, err := physstats.PoissonPmf(0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("P(N = 0; mu = 0) = %.10g\n", p)
	// Output:
	// P(N = 0; mu = 0) = 1
}

func Example_errors() {
	// docs:start
	_, err := physstats.NormalSf(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, physstats.ErrInvalidInput))
	var invalid *physstats.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: z; reason: must not be NaN
	// error: invalid input z: must not be NaN
}

func ExampleFractionIntervalWilson() {
	// docs:start
	ci, err := physstats.FractionIntervalWilson(0, 5, 0.683)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("fraction interval = [%.6g, %.6g]\n", ci[0], ci[1])
	// docs:end

	// Output:
	// fraction interval = [0, 0.166845]
}
