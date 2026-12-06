package physstats

import (
	"strings"
	"testing"
)

func TestReplayAsimov(t *testing.T) {
	replayAsimov[float64](t)
	replayAsimov[float32](t)
}

func replayAsimov[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []T{floor(T(-0.5)) + 1, exp(T(0)) - 1, expM1(T(0)), ln(T(1)), erfc(T(0)) - 1, lnGamma(T(1)), fmin(T(1), T(2)) - 1} {
		if v != 0 {
			t.Errorf("float helper: %g", v)
		}
	}
	for _, err := range []error{checkFinite("v", T(0)), checkMean("v", T(0)), checkCount("v", 0), checkLevel("v", T(0.5))} {
		if err != nil {
			t.Error(err)
		}
	}
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func(replayCase) ([]T, error)
	}{
		{"asimov_discovery_z", 22, 7, replay2(AsimovDiscoveryZ[T])},
		{"asimov_discovery_z_unc", 19, 4, replay3(AsimovDiscoveryZUnc[T])},
		{"asimov_exclusion_z", 15, 3, replay2(AsimovExclusionZ[T])},
	} {
		report, err := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		if err != nil || report.rows != tc.rows || report.errorRows != tc.errors {
			t.Errorf("failed rows: %s counts=%+v err=%v", tc.name, report, err)
		}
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
