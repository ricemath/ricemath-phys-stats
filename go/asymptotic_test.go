package physstats

import (
	"errors"
	"math"
	"testing"
)

func TestPValueFromQPValueQTildeClsFromQExpectedClsLimitReplay(t *testing.T) {
	replayAsymptotic[float64](t)
	replayAsymptotic[float32](t)
}

func replayAsymptotic[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(replayCase) ([]T, error)
		rows, rows32 int
	}{
		{"p_value_from_q", func(c replayCase) ([]T, error) {
			v, err := PValueFromQ(arg[T](c, 0))
			return v[:], err
		}, 23, 21},
		{"p_value_q_tilde", func(c replayCase) ([]T, error) {
			v, err := PValueQTilde(arg[T](c, 0), arg[T](c, 1))
			return v[:], err
		}, 23, 19},
		{"cls_from_q", replay2(ClsFromQ[T]), 12, 12},
		{"expected_cls_limit", replay3(ExpectedClsLimit[T]), 12, 12},
	} {
		report, err := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		rows := tc.rows
		if is32[T]() {
			rows = tc.rows32
		}
		if err != nil || report.rows != rows || report.errorRows != 3 {
			t.Errorf("%s: counts=%+v err=%v", tc.name, report, err)
		}
	}
}

func TestPValueFromQHalfChiSquareAndMonotoneTail(t *testing.T) {
	halfChiSquare[float64](t)
	halfChiSquare[float32](t)
}

func halfChiSquare[T Float](t *testing.T) {
	t.Helper()
	v, err := PValueFromQ(T(25))
	if err != nil {
		t.Fatal(err)
	}
	sameFloat(t, v[1], T(5))
	sameFloat(t, v[0], normalTail(t, T(5)))
	last := T(1)
	for _, q := range []T{0, 1, 4, 9, 25, 64} {
		v, err = PValueFromQ(q)
		if err != nil {
			t.Fatal(err)
		}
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
			a, err := PValueFromQ(q)
			if err != nil {
				t.Fatal(err)
			}
			b, err := PValueQTilde(q, m)
			if err != nil {
				t.Fatal(err)
			}
			for i := range a {
				sameFloat(t, a[i], b[i])
			}
		}
		at, err := PValueQTilde(r, m)
		if err != nil {
			t.Fatal(err)
		}
		above, err := PValueQTilde(r*(1+epsilon[T]()), m)
		if err != nil {
			t.Fatal(err)
		}
		for i := range at {
			if abs(at[i]-above[i]) > 4*epsilon[T]() {
				t.Errorf("discontinuous boundary: %g", m)
			}
		}
		v, err := PValueQTilde(2*r, m)
		if err != nil {
			t.Fatal(err)
		}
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
		v, err := ClsFromQ(T(4), qa)
		cls := mustValue(t, v, err)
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
	v, err := ExpectedClsLimit(T(1), T(0.95), T(0))
	median := mustValue(t, v, err)
	if abs(median-normalQuantile(t, T(0.025))) > 4*epsilon[T]() {
		t.Errorf("median: %g", median)
	}
	last := T(0)
	for _, n := range []T{-2, -1, 0, 1, 2} {
		v, err = ExpectedClsLimit(T(1), T(0.95), n)
		limit := mustValue(t, v, err)
		if limit <= last {
			t.Errorf("band order at %g: %g", n, limit)
		}
		v, err = ExpectedClsLimit(T(2), T(0.95), n)
		sameFloat(t, mustValue(t, v, err), 2*limit)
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
