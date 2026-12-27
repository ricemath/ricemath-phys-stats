package physstats

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given 5 and 0 counts, when the ratio interval is calculated, then the upper limit is absent.
func TestCountRatioIntervalNoUpperLimit(t *testing.T) {
	low, _, hasHigh, err := CountRatioInterval(5, 0, 1.0, 1.0, 0.9, RatioMethod[float64]{Kind: RatioExact})
	requireCondition(t, err == nil && low > 0 && !hasHigh, "low=%v hasHigh=%v err=%v", low, hasHigh, err)
}

// Given equal exposures, when the hardness interval is calculated, then it is (r-1)/(r+1) of the ratio limits.
func TestHardnessRatioIntervalMapsRatio(t *testing.T) {
	m := RatioMethod[float64]{Kind: RatioExact}
	lo, hi, _, err := CountRatioInterval(5, 2, 1.0, 1.0, 0.9, m)
	h, err2 := HardnessRatioInterval(5, 2, 1.0, 1.0, 0.9, m)
	requireCondition(t, err == nil && err2 == nil, "errors %v %v", err, err2)
	d := func(x, y float64) bool { return x-y < 1e-12 && y-x < 1e-12 }
	requireCondition(t, d(h[0], (lo-1)/(lo+1)) && d(h[1], (hi-1)/(hi+1)) && h[0] >= -1 && h[1] <= 1, "h=%v", h)
}

// Given each oracle row of tests/data/count_ratio.tsv, when it is replayed through the Go functions, then the limits agree within the tolerance and an absent limit is not a number.
func TestCountRatioOracleReplay(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/count_ratio.tsv")), "\n") {
		cols := strings.Split(line, "\t")
		if len(cols) != 3 || strings.HasPrefix(line, "#") {
			continue
		}
		vals := strings.Fields(cols[2])
		rows++
		f := strings.Split(cols[1], "|")
		a, errA := strconv.ParseUint(f[0], 10, 32)
		b, errB := strconv.ParseUint(f[1], 10, 32)
		if errA != nil || errB != nil {
			t.Fatalf("bad count in row %q", line)
		}
		num := func(s string) float64 {
			if s == "none" {
				return 0
			}
			v, errF := strconv.ParseFloat(s, 64)
			if errF != nil {
				t.Fatalf("bad number %q in row %q", s, line)
			}
			return v
		}
		m := RatioMethod[float64]{Kind: map[string]RatioKind{"exact": RatioExact, "wilson": RatioWilson, "bayes": RatioBayes}[f[5]]}
		if m.Kind == RatioBayes {
			m.PriorA, m.PriorB = num(f[6]), num(f[7])
		}
		wantLo, wantHi := num(vals[0]), num(vals[1])
		within := func(x, y float64) bool { return math.Abs(x-y) <= 1e-9+1e-9*math.Abs(y) }
		switch cols[0] {
		case "ratio":
			lo, hi, hasHigh, err := CountRatioInterval(uint32(a), uint32(b), num(f[2]), num(f[3]), num(f[4]), m)
			requireCondition(t, err == nil && within(lo, wantLo), "row %q lo=%v err=%v", line, lo, err)
			if vals[1] == "none" {
				requireCondition(t, !hasHigh && hi == 0, "row %q: absent high must have hasHigh false", line)
			} else {
				requireCondition(t, hasHigh && within(hi, wantHi), "row %q hi=%v", line, hi)
			}
		case "hardness":
			h, err := HardnessRatioInterval(uint32(a), uint32(b), num(f[2]), num(f[3]), num(f[4]), m)
			requireCondition(t, err == nil && within(h[0], wantLo) && within(h[1], wantHi), "row %q h=%v err=%v", line, h, err)
		}
	}
	requireCondition(t, rows == 42, "rows=%d", rows)
}
