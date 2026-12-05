package physstats

import (
	"errors"
	"math"
	"testing"
)

func TestPValueFromQHalfChiSquareAndMonotoneTail(t *testing.T) {
	halfChiSquare[float64](t)
	halfChiSquare[float32](t)
}

func halfChiSquare[T Float](t *testing.T) {
	t.Helper()
	v := checked[[2]T](t)(PValueFromQ(T(25)))
	sameFloat(t, v[1], T(5))
	sameFloat(t, v[0], normalTail(t, T(5)))
	last := T(1)
	for _, q := range []T{0, 1, 4, 9, 25, 64} {
		v = checked[[2]T](t)(PValueFromQ(q))
		if v[0] >= last {
			t.Errorf("nondecreasing at q=%g", q)
		}
		last = v[0]
	}
}

func TestPValueQTildeBoundaryAndUpperBranch(t *testing.T) {
	qTildeBoundary[float64](t)
	qTildeBoundary[float32](t)
}

func qTildeBoundary[T Float](t *testing.T) {
	t.Helper()
	for _, m := range []T{0.5, 1, 2, 5} {
		r := m * m
		for _, q := range []T{0, r * 0.5, r} {
			a := checked[[2]T](t)(PValueFromQ(q))
			b := checked[[2]T](t)(PValueQTilde(q, m))
			for i := range a {
				sameFloat(t, a[i], b[i])
			}
		}
		at := checked[[2]T](t)(PValueQTilde(r, m))
		above := checked[[2]T](t)(PValueQTilde(r*(1+epsilon[T]()), m))
		for i := range at {
			if abs(at[i]-above[i]) > 4*epsilon[T]() {
				t.Errorf("discontinuous boundary: %g", m)
			}
		}
		v := checked[[2]T](t)(PValueQTilde(2*r, m))
		sameFloat(t, v[1], (3*r)/(2*m))
		sameFloat(t, v[0], normalTail(t, v[1]))
	}
}

func TestClsFromQBoundedAndDecreasesWithAsimovQ(t *testing.T) {
	clsOrder[float64](t)
	clsOrder[float32](t)
}

func clsOrder[T Float](t *testing.T) {
	t.Helper()
	last := T(2)
	for _, qa := range []T{0, 1, 4, 9, 25} {
		cls := checked[T](t)(ClsFromQ(T(4), qa))
		if cls <= 0 || cls > 1 || cls >= last {
			t.Errorf("CLs at qa=%g: %g", qa, cls)
		}
		last = cls
	}
}

func TestExpectedClsLimitMedianAndExpectedBandOrder(t *testing.T) {
	expectedBands[float64](t)
	expectedBands[float32](t)
}

func expectedBands[T Float](t *testing.T) {
	t.Helper()
	median := checked[T](t)(ExpectedClsLimit(T(1), T(0.95), T(0)))
	if abs(median-normalQuantile(t, T(0.025))) > 4*epsilon[T]() {
		t.Errorf("median: %g", median)
	}
	last := T(0)
	for _, n := range []T{-2, -1, 0, 1, 2} {
		limit := checked[T](t)(ExpectedClsLimit(T(1), T(0.95), n))
		if limit <= last {
			t.Errorf("band order at %g: %g", n, limit)
		}
		sameFloat(t, checked[T](t)(ExpectedClsLimit(T(2), T(0.95), n)), 2*limit)
		last = limit
	}
}

func TestPValueFromQPValueQTildeClsFromQExpectedClsLimitInputOrder(t *testing.T) {
	asymptoticInputRules[float64](t, math.MaxFloat64, 0x1p-1022)
	asymptoticInputRules[float32](t, math.MaxFloat32, 0x1p-126)
}

func asymptoticInputRules[T Float](t *testing.T, maxValue, minNormal T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, tc := range []struct {
		name, reason string
		call         func() error
	}{
		{"q", "must be at least 0", func() error { _, err := PValueFromQ(T(-1)); return err }},
		{"q", "must be finite", func() error { _, err := PValueFromQ(inf); return err }},
		{"q", "must be at least 0", func() error { _, err := PValueQTilde(T(-1), T(0)); return err }},
		{"mu_over_sigma", "must be above 0", func() error { _, err := PValueQTilde(T(0), T(0)); return err }},
		{"mu_over_sigma", "must be finite", func() error { _, err := PValueQTilde(T(0), nan); return err }},
		{"q", "must be at least 0", func() error { _, err := ClsFromQ(T(-1), nan); return err }},
		{"q_asimov", "must be at least 0", func() error { _, err := ClsFromQ(T(0), T(-1)); return err }},
		{"q_asimov", "must be finite", func() error { _, err := ClsFromQ(T(0), nan); return err }},
		{"sigma", "must be above 0", func() error { _, err := ExpectedClsLimit(T(0), nan, nan); return err }},
		{"cl", "must be above 0 and below 1", func() error { _, err := ExpectedClsLimit(T(1), T(1), nan); return err }},
		{"n_sigma", "must be finite", func() error { _, err := ExpectedClsLimit(T(1), T(0.5), inf); return err }},
	} {
		requireInput(t, tc.call(), tc.name, tc.reason)
	}
	for _, call := range []func() error{
		func() error { _, err := PValueQTilde(maxValue, minNormal); return err },
		func() error { _, err := ClsFromQ(maxValue, T(0)); return err },
		func() error { _, err := ExpectedClsLimit(T(1), T(0.5), T(-100)); return err },
		func() error { _, err := ExpectedClsLimit(maxValue, T(0.95), T(0)); return err },
	} {
		var noValue *NoValueError
		if err := call(); !errors.As(err, &noValue) {
			t.Errorf("expected NoValue, got %v", err)
		}
	}
}
