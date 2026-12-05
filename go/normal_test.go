package physstats

import (
	"errors"
	"math"
	"testing"
)

func TestNormalSfNormalCdfZFromPPValueFromQPValueQTildeClsFromQExpectedClsLimitReplay(t *testing.T) {
	replayNormalAsymptotic[float64](t, math.MaxFloat64)
	replayNormalAsymptotic[float32](t, math.MaxFloat32)
}

func replayNormalAsymptotic[T Float](t *testing.T, maxValue T) {
	t.Helper()
	for _, tc := range []struct {
		name                           string
		f                              func(replayCase) ([]T, error)
		rows, errors, rows32, errors32 int
	}{
		{"normal_sf", replayUnary(NormalSf[T]), 20, 1, 16, 1},
		{"normal_cdf", replayUnary(NormalCdf[T]), 13, 1, 11, 1},
		{"z_from_p", replayUnary(ZFromP[T]), 23, 7, 23, 10},
		{"p_value_from_q", func(c replayCase) ([]T, error) {
			v, err := PValueFromQ(arg[T](c, 0))
			return v[:], err
		}, 23, 3, 21, 3},
		{"p_value_q_tilde", func(c replayCase) ([]T, error) {
			v, err := PValueQTilde(arg[T](c, 0), arg[T](c, 1))
			return v[:], err
		}, 23, 3, 19, 3},
		{"cls_from_q", replay2(ClsFromQ[T]), 12, 3, 12, 3},
		{"expected_cls_limit", replay3(ExpectedClsLimit[T]), 12, 3, 12, 3},
	} {
		report, err := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		rows, errs := tc.rows, tc.errors
		if is32[T]() {
			rows, errs = tc.rows32, tc.errors32
		}
		requireCondition(t, !(err != nil || report.rows != rows || report.errorRows != errs), "%s: counts=%+v err=%v", tc.name, report, err)
		if tc.name == "z_from_p" && report.xRows <= 10 {
			t.Error("missing route X coverage")
		}
	}
	asymptoticProperties[T](t)
	qTildeBoundary[T](t)
	normalInputRules(t, normalMin[T]())
	asymptoticInputRules(t, maxValue, normalMin[T]())
}

func replayUnary[T Float](f func(T) (T, error)) func(replayCase) ([]T, error) {
	return func(c replayCase) ([]T, error) { v, err := f(arg[T](c, 0)); return []T{v}, err }
}

// checked binds the test so multi-result numerical calls share one error check.
func checked[V any](t *testing.T) func(V, error) V {
	t.Helper()
	return func(v V, err error) V {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
}

func sameFloat[T Float](t *testing.T, a, b T) {
	t.Helper()
	requireCondition(t, !(math.Float64bits(float64(a)) != math.Float64bits(float64(b))), "bits differ: %g != %g", a, b)
}

func TestNormalSfNormalCdfZFromPSymmetryRoundTripAndReflection(t *testing.T) {
	for _, z := range []float64{0, 0.1, 0.5, 1, 1.96, 3, 6} {
		a, b := checked[float64](t)(NormalSf(z)), checked[float64](t)(NormalSf(-z))
		requireCondition(t, !(math.Abs(a+b-1) > 2*0x1p-52), "symmetry at %g", z)
		sameFloat(t, checked[float64](t)(NormalCdf(z)), b)
	}

	for _, z := range []float64{-1.5, -0.25, 0, 0.25, 1, 1.5, 2.5, 5, 6, 8, 20, 30, 37} {
		p := checked[float64](t)(NormalSf(z))
		sameFloat(t, p, checked[float64](t)(NormalCdf(-z)))
		back := checked[float64](t)(ZFromP(p))
		requireCondition(t, !(math.Abs(back-z) > 1e-14*math.Abs(z)), "round trip %g: %g", z, back)
	}
	for _, p := range []float64{0.6, 0.75, 0.9, 0.999} {
		sameFloat(t, checked[float64](t)(ZFromP(p)), -checked[float64](t)(ZFromP(1-p)))
	}
	if z := checked[float32](t)(ZFromP(float32(1e-30))); math.Abs(float64(z)-11.464024) >= 1e-4 {
		t.Errorf("float32 tail: %g", z)
	}
	if back := checked[float32](t)(ZFromP(checked[float32](t)(NormalSf(float32(3))))); abs(back-3) > 3e-5 {
		t.Errorf("float32 round trip: %g", back)
	}
}

func TestNormalSfMonotoneTail(t *testing.T) {
	last := 1.0
	for k := 0; k <= 75; k++ {
		z := float64(k) * 0.5
		p := checked[float64](t)(NormalSf(z))
		requireCondition(t, !(p >= last || p <= 0), "nondecreasing tail at %g: %g", z, p)
		last = p
	}
}

func requireInput(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	requireCondition(t, !(!errors.As(err, &input) || input.Name != name || input.Reason != reason), "expected InvalidInput %s (%s), got %v", name, reason, err)
}

func normalInputRules[T Float](t *testing.T, minNormal T) {
	t.Helper()
	for _, f := range []func(T) (T, error){NormalSf[T], NormalCdf[T]} {
		_, err := f(T(math.NaN()))
		requireInput(t, err, "z", "must not be NaN")
	}
	for _, tc := range []struct{ z, sf, cdf T }{
		{T(math.Inf(1)), 0, 1}, {T(math.Inf(-1)), 1, 0},
	} {
		sameFloat(t, checked[T](t)(NormalSf(tc.z)), tc.sf)
		sameFloat(t, checked[T](t)(NormalCdf(tc.z)), tc.cdf)
	}
	for _, p := range []T{0, -0.5, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), minNormal / 2, 1} {
		_, err := ZFromP(p)
		reason := "must be above 0"
		switch {
		case !isFinite(p):
			reason = "must be finite"
		case p > 0:
			reason = "must be at least the smallest normal value and below 1"
		}
		requireInput(t, err, "p", reason)
	}
	p := checked[T](t)(NormalSf(checked[T](t)(ZFromP(minNormal))))
	requireCondition(t, !(abs(p/minNormal-1) > 4096*epsilon[T]()), "minimum normal round trip: %g", p)
	sameFloat(t, checked[T](t)(ZFromP(T(0.5))), T(0))
}

func requireCondition(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Errorf(format, args...)
	}
}
