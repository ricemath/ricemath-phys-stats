package physstats

import (
	"errors"
	"math"
	"testing"
)

// Given simple decreasing functions, when solved, then roots match closed forms.
func TestRootDecreasingRootsOfSimpleFunctions(t *testing.T) {
	sameFloat(t, checked[float64](t)(rootDecreasing(func(x float64) (float64, error) { return 2 - x, nil }, 0, 1)), 2.0)
	sameFloat(t, checked[float64](t)(rootDecreasing(func(x float64) (float64, error) { return -x, nil }, 0, 1)), 0.0)
	r := checked[float64](t)(rootDecreasing(func(x float64) (float64, error) { return math.Exp(-x) - 0.5, nil }, 0, 1))
	requireCondition(t, math.Abs(r-math.Ln2) <= 2*epsilon[float64]()*math.Ln2, "exponential root: %g", r)
	s := checked[float32](t)(rootDecreasing(func(x float32) (float32, error) { return 1e6 - x*x, nil }, 0, 1))
	requireCondition(t, abs(s-1000) <= 1e-4, "quadratic root: %g", s)
}

// Given NaN, missing brackets, or callback errors, when solved, then errors propagate.
func TestRootDecreasingFaults(t *testing.T) {
	_, err := rootDecreasing(func(float64) (float64, error) { return 1, nil }, 0, 1)
	requireCondition(t, errors.Is(err, ErrNoValue), "no bracket: %v", err)
	_, err = rootDecreasing(func(float32) (float32, error) { return float32(math.NaN()), nil }, 0, 1)
	requireCondition(t, errors.Is(err, ErrNoValue), "NaN: %v", err)
	input := &InvalidInputError{Name: "x", Reason: "r"}
	_, err = rootDecreasing(func(float64) (float64, error) { return 0, input }, 0, 1)
	requireInput(t, err, "x", "r")
	requireCondition(t, errors.Is(err, input), "callback identity: %v", err)
}
