package physstats

import (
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

// Route P: order, small-signal limits, and zero uncertainty, for both types.
func TestAsimovProperties(t *testing.T) {
	asimovProperties[float64](t)
	asimovProperties[float32](t)
}

func asimovProperties[T Float](t *testing.T) {
	t.Helper()
	value := func(s, b, sigma T) T {
		v, err := AsimovDiscoveryZUnc(s, b, sigma)
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	for _, pair := range [][2]T{{0, 1}, {1e-8, 100}, {1e-4, 100}, {1, 1}, {5, 10}, {10, 3}} {
		s, b := pair[0], pair[1]
		disc, err := AsimovDiscoveryZ(s, b)
		if err != nil {
			t.Fatal(err)
		}
		for _, sigma := range []T{0, fromF64[T](1e-200)} {
			if math.Float64bits(float64(disc)) != math.Float64bits(float64(value(s, b, sigma))) {
				t.Errorf("zero uncertainty bits: %v", pair)
			}
		}
	}
	for _, s := range []T{1e-8, 1e-4, 0.1, 1, 10} {
		disc := value(s, 100, 0)
		excl, err := AsimovExclusionZ(s, 100)
		// At tiny signals float32 rounds the two significances to the same value.
		if err != nil || excl <= 0 || disc < excl || (!is32[T]() && disc <= excl) {
			t.Errorf("discovery/exclusion s=%g: %g %g %v", s, disc, excl, err)
		}
		if s <= 1e-8 && (abs(disc-s/10) > 1e-6*(s/10) || abs(excl-s/10) > 1e-6*(s/10)) {
			t.Error("small-signal limit")
		}
	}
	previous := value(5, 10, 0)
	for _, sigma := range []T{0.1, 1, 3, 10} {
		z := value(5, 10, sigma)
		if z >= previous {
			t.Error("uncertainty must lower significance")
		}
		previous = z
	}
	previous = 0
	for _, s := range []T{0.5, 1, 2, 4} {
		z := value(s, 3, 0)
		if z <= previous {
			t.Error("signal must raise significance")
		}
		previous = z
	}
	want := fromF64[T](1e-12 * (1 - 1e-12/6))
	if abs(value(1e-12, 1, 0)-want) > 4*epsilon[T]()*want {
		t.Error("tiny signal lost digits")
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
