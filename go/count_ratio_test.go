package physstats

import "testing"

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
