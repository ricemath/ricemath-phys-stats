package physstats

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestReplayAsimov(t *testing.T) {
	replayAsimov[float64](t)
	replayAsimov[float32](t)
}

func replayAsimov[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		run          func(*testing.T, string) replayReport
	}{
		{"asimov_discovery_z", 22, 7, func(t *testing.T, name string) replayReport { return replay2(t, name, AsimovDiscoveryZ[T]) }},
		{"asimov_discovery_z_unc", 19, 4, func(t *testing.T, name string) replayReport { return replay3(t, name, AsimovDiscoveryZUnc[T]) }},
		{"asimov_exclusion_z", 15, 3, func(t *testing.T, name string) replayReport { return replay2(t, name, AsimovExclusionZ[T]) }},
	} {
		report := tc.run(t, tc.name)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		if report.rows != tc.rows || report.errorRows != tc.errors {
			t.Errorf("%s counts: %+v", tc.name, report)
		}
	}
}

func mustValue[T Float](t *testing.T, value T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return value
}

func discovery(t *testing.T, s, b float64) float64 {
	t.Helper()
	v, err := AsimovDiscoveryZ(s, b)
	return mustValue(t, v, err)
}

func TestAsimovDiscoveryAboveExclusion(t *testing.T) {
	for _, s := range []float64{1e-8, 1e-4, 0.1, 1, 10} {
		disc := discovery(t, s, 100)
		v, err := AsimovExclusionZ(s, 100)
		excl := mustValue(t, v, err)
		if disc <= excl || excl <= 0 {
			t.Errorf("s=%g discovery=%g exclusion=%g", s, disc, excl)
		}
		if s <= 1e-8 {
			approx := s / math.Sqrt(100)
			if math.Abs(disc-approx) > 1e-6*approx || math.Abs(excl-approx) > 1e-6*approx {
				t.Error("small-signal limit")
			}
		}
	}
}

func TestAsimovZeroUncertaintyMatchesBits(t *testing.T) {
	zeroUncertainty[float64](t, [][2]float64{{0, 1}, {1e-8, 100}, {1, 1}, {5, 10}, {10, 3}}, 1e-200)
	zeroUncertainty[float32](t, [][2]float32{{0, 1}, {1e-4, 100}, {5, 10}}, 1e-30)
}

func zeroUncertainty[T Float](t *testing.T, pairs [][2]T, tiny T) {
	t.Helper()
	for _, pair := range pairs {
		v, err := AsimovDiscoveryZ(pair[0], pair[1])
		plain := mustValue(t, v, err)
		for _, sigma := range []T{0, tiny} {
			u, err := AsimovDiscoveryZUnc(pair[0], pair[1], sigma)
			unc := mustValue(t, u, err)
			if math.Float64bits(float64(plain)) != math.Float64bits(float64(unc)) {
				t.Errorf("%v sigma=%g: %g != %g", pair, sigma, plain, unc)
			}
		}
	}
}

func TestAsimovUncertaintyLowersSignificance(t *testing.T) {
	previous := math.Inf(1)
	for _, sigma := range []float64{0.1, 1, 3, 10} {
		v, err := AsimovDiscoveryZUnc(5, 10, sigma)
		z := mustValue(t, v, err)
		if z >= previous {
			t.Errorf("sigma=%g: %g >= %g", sigma, z, previous)
		}
		previous = z
	}
}

func TestAsimovDiscoveryRisesWithSignal(t *testing.T) {
	previous := 0.0
	for _, s := range []float64{0.5, 1, 2, 4} {
		z := discovery(t, s, 3)
		if z <= previous {
			t.Errorf("s=%g: %g <= %g", s, z, previous)
		}
		previous = z
	}
}

func TestAsimovTinySignalKeepsDigits(t *testing.T) {
	z := discovery(t, 1e-12, 1)
	// Leading and next terms of s*(1-s/6) for b=1, independent of the implementation.
	want := 1e-12 * (1 - 1e-12/6)
	if math.Abs(z-want) > 4*0x1p-52*want {
		t.Errorf("got %.17g want %.17g", z, want)
	}
}

func TestReplayRejectsPerturbation(t *testing.T) {
	for _, delta := range []float64{0x1p-40, 1e-6} {
		_, err := replay[float64]("asimov_discovery_z", func(c replayCase) ([]float64, error) {
			v, callErr := AsimovDiscoveryZ(arg[float64](c, 0), arg[float64](c, 1))
			return []float64{v * (1 + delta)}, callErr
		})
		if err == nil || !strings.HasPrefix(err.Error(), "failed rows") {
			t.Errorf("delta=%g: %v", delta, err)
		}
	}
}

func TestAsimovFloatHelpers(t *testing.T) {
	testFloatHelpers[float32](t)
	testFloatHelpers[float64](t)
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name      string
		got, want T
	}{
		{"abs", abs(T(-2)), 2},
		{"floor", floor(T(-0.5)), -1},
		{"sqrt", sqrt(T(9)), 3},
		{"exp", exp(T(0)), 1},
		{"expm1", expM1(T(0)), 0},
		{"log", ln(T(1)), 0},
		{"log1p", ln1p(T(0)), 0},
		{"erfc", erfc(T(0)), 1},
		{"lgamma", lnGamma(T(1)), 0},
		{"min", fmin(T(1), T(2)), 1},
		{"max", fmax(T(1), T(2)), 2},
	} {
		if tc.got != tc.want {
			t.Errorf("%s: %g != %g", tc.name, tc.got, tc.want)
		}
	}
	if (is32[T]() && epsilon[T]() != T(0x1p-23)) || (!is32[T]() && epsilon[T]() != T(0x1p-52)) {
		t.Error("epsilon")
	}
	nan := fromF64[T](math.NaN())
	if fmin(nan, T(2)) != 2 || fmax(nan, T(2)) != 2 || !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) {
		t.Error("NaN operand order")
	}
	negativeZero := fromF64[T](math.Copysign(0, -1))
	if !math.Signbit(float64(fmin(T(0), negativeZero))) || !math.Signbit(float64(fmax(T(0), negativeZero))) {
		t.Error("signed zero tie")
	}
	for _, tc := range []struct {
		got    error
		reason string
	}{
		{checkFinite("v", nan), "must be finite"},
		{checkNonneg("v", T(-1)), "must be at least 0"},
		{checkPositive("v", T(0)), "must be above 0"},
		{checkMean("v", T(10_000_001)), "must be at most 1e7"},
		{checkCount("v", 1_000_001), "must be at most 1e6"},
		{checkLevel("v", T(1)), "must be above 0 and below 1"},
	} {
		var input *InvalidInputError
		if !errors.As(tc.got, &input) || input.Name != "v" || input.Reason != tc.reason {
			t.Errorf("check: %v want %q", tc.got, tc.reason)
		}
	}
	for _, err := range []error{checkFinite("v", T(-1)), checkNonneg("v", T(0)), checkPositive("v", T(1)), checkMean("v", T(1e7)), checkCount("v", 1_000_000), checkLevel("v", T(0.5))} {
		if err != nil {
			t.Error(err)
		}
	}
}
