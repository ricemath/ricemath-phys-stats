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

// Given adjacent endpoints, when bisected, then no interior probe is made.
func TestRootDecreasingAdjacentBracketHasNoExtraEvaluations(t *testing.T) {
	for _, lo := range []float64{1, math.Nextafter(1, 2)} {
		hi, calls := math.Nextafter(lo, 2), 0
		r := checked[float64](t)(rootDecreasing(func(x float64) (float64, error) {
			calls++
			requireCondition(t, calls <= 2, "extra adjacent probe")
			if x <= lo {
				return 1, nil
			}
			return -1, nil
		}, lo, hi))
		sameFloat(t, r, hi)
		requireCondition(t, calls == 2, "calls=%d", calls)
	}
}

// Given an exact root, when bisected, then it stays the upper endpoint.
func TestRootDecreasingExactZeroIsSmallestNonpositiveProbe(t *testing.T) {
	calls := 0
	r := checked[float64](t)(rootDecreasing(func(x float64) (float64, error) { calls++; return 1 - x, nil }, 0, 2))
	sameFloat(t, r, 1.0)
	requireCondition(t, calls == 56, "calls=%d", calls)
}

// Given no crossing, when doubling, then overflow bounds the evaluations for each type.
func TestRootDecreasingNoUpperEndHasBoundedEvaluations(t *testing.T) {
	rootBound[float64](t, 1025)
	rootBound[float32](t, 129)
}

func rootBound[T Float](t *testing.T, want int) {
	t.Helper()
	calls := 0
	_, err := rootDecreasing(func(T) (T, error) {
		calls++
		requireCondition(t, calls <= want, "unbounded doubling")
		return 1, nil
	}, T(0), T(1))
	requireCondition(t, errors.Is(err, ErrNoValue) && calls == want, "calls=%d err=%v", calls, err)
}
