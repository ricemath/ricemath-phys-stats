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
		f            any
	}{
		{"asimov_discovery_z", 22, 7, AsimovDiscoveryZ[T]},
		{"asimov_discovery_z_unc", 19, 4, AsimovDiscoveryZUnc[T]},
		{"asimov_exclusion_z", 15, 3, AsimovExclusionZ[T]},
	} {
		report := replayScalar[T](t, tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		if report.rows != tc.rows || report.errorRows != tc.errors {
			t.Errorf("%s counts: %+v", tc.name, report)
		}
	}
}

func TestAsimovTinySignalKeepsDigits(t *testing.T) {
	z, err := AsimovDiscoveryZ(1e-12, 1.0)
	want := 1e-12 * (1 - 1e-12/6)
	if err != nil || math.Abs(z-want) > 4*0x1p-52*want {
		t.Errorf("tiny signal: %g %v", z, err)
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
