package physstats

import (
	"errors"
	"math"
	"testing"
)

// Given both tables, when FC functions run, then all O/X rows and error names match.
func TestFcAcceptanceFcIntervalReplay(t *testing.T) {
	fcReplay[float64](t)
	fcReplay[float32](t)
}

func fcReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func(replayCase) ([]T, error)
	}{
		{"fc_acceptance", 23, 3, func(c replayCase) ([]T, error) {
			v, e := FcAcceptance(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
			return counts[T](v[:]), e
		}},
		{"fc_interval", 20, 4, func(c replayCase) ([]T, error) {
			v, e := FcInterval(c.count(0), arg[T](c, 1), arg[T](c, 2), arg[T](c, 3), arg[T](c, 4))
			return v[:], e
		}},
	} {
		r, e := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		requireCondition(t, e == nil && r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v %v", tc.name, r, e)
	}
}

func fcProbability(low, high uint32, mean float64) float64 {
	sum := 0.0
	for k := low; k <= high; k++ {
		sum += checkedPmf(k, mean)
	}
	return sum
}

func checkedPmf(n uint32, mu float64) float64 {
	v, _ := PoissonPmf(n, mu)
	return v
}

func fcTestRank(n uint32, mean, b float64) float64 {
	return checkedPmf(n, mean) / checkedPmf(n, math.Max(float64(n), b))
}

// Given several means, when acceptance grows, then it covers cl minimally and holds a mode candidate.
func TestFcAcceptanceHoldsTheLevelAndTheMode(t *testing.T) {
	for _, mu := range []float64{0.5, 2, 7.5} {
		for _, b := range []float64{0, 3} {
			v := checked[[2]uint32](t)(FcAcceptance(mu, b, 0.9))
			low, high, mean := v[0], v[1], mu+b
			covered := fcProbability(low, high, mean)
			shorter := 0.0
			if low < high {
				if fcTestRank(low, mean, b) >= fcTestRank(high, mean, b) {
					shorter = fcProbability(low, high-1, mean)
				} else {
					shorter = fcProbability(low+1, high, mean)
				}
			}
			mode := uint32(math.Floor(mean))
			requireCondition(t, covered >= 0.9 && shorter < 0.9, "coverage mu=%g b=%g %v %g %g", mu, b, v, covered, shorter)
			requireCondition(t, (low <= mode && mode <= high) || (low <= mode+1 && mode+1 <= high), "mode: %v", v)
		}
	}
}

// Given zero counts, when background rises, then the lower bound stays zero and the upper falls.
func TestFcIntervalOfZeroFallsWithBackground(t *testing.T) {
	previous := math.MaxFloat64
	for _, b := range []float64{0, 1, 3} {
		v := checked[[2]float64](t)(FcInterval(0, b, 0.9, 0.01, 10.005))
		requireCondition(t, math.Float64bits(v[0]) == 0 && v[1] < previous, "b=%g %v", b, v)
		previous = v[1]
	}
}

// Given increasing counts, when inverted, then upper bounds rise and a truncated grid has no value.
func TestFcIntervalUpperEndRisesWithN(t *testing.T) {
	previous := 0.0
	for _, n := range []uint32{2, 4, 6} {
		v := checked[[2]float64](t)(FcInterval(n, 3.0, 0.9, 0.01, 20.005))
		requireCondition(t, v[1] > previous && v[0] < v[1], "n=%d %v", n, v)
		previous = v[1]
		_, e := FcInterval(n, 3.0, 0.9, 0.01, v[0])
		var missing *NoValueError
		requireCondition(t, errors.As(e, &missing), "truncated: %v", e)
	}
}

// Given invalid acceptance inputs, when checked, then errors.As exposes the Rust input name and precedence.
func TestFcAcceptanceInputRules(t *testing.T) {
	for _, tc := range []struct {
		mu, b, cl float64
		name      string
	}{
		{-1, -1, 0, "mu"},
		{math.NaN(), 0, 0.9, "mu"},
		{math.Inf(1), 0, 0.9, "mu"},
		{1e7 + 1, 0, 0.9, "mu"},
		{0, -1, 0, "b"},
		{0, math.NaN(), 0.9, "b"},
		{0, 1e7 + 1, 0.9, "b"},
		{6e6, 6e6, 0, "mu"},
		{0, 0, 0, "cl"},
		{0, 0, 1, "cl"},
		{0, 0, math.NaN(), "cl"},
	} {
		_, e := FcAcceptance(tc.mu, tc.b, tc.cl)
		var input *InvalidInputError
		requireCondition(t, errors.As(e, &input) && input.Name == tc.name, "%+v: %v", tc, e)
	}
	v := checked[[2]uint32](t)(FcAcceptance(0.0, 0.0, 0.9))
	requireCondition(t, v == [2]uint32{}, "zero mean: %v", v)
}

// Given invalid grids or counts, when inverted, then validation precedes scanning and names the input.
func TestFcIntervalInputRules(t *testing.T) {
	for _, tc := range []struct {
		n                uint32
		b, cl, step, max float64
		name             string
	}{
		{1_000_001, -1, 0, 0, -1, "n"},
		{0, -1, 0, 0, -1, "b"},
		{0, 0, 0, 0, -1, "cl"},
		{0, 0, 0.9, 0, -1, "step"},
		{0, 0, 0.9, math.NaN(), 0, "step"},
		{0, 0, 0.9, 1, -1, "mu_max"},
		{0, 0, 0.9, 1, math.Inf(1), "mu_max"},
		{0, 0, 0.9, 1e-7, 1, "step"},
		{0, 1e7, 0.9, 1e7 + 1, 1e7 + 1, "mu"},
	} {
		_, e := FcInterval(tc.n, tc.b, tc.cl, tc.step, tc.max)
		var input *InvalidInputError
		requireCondition(t, errors.As(e, &input) && input.Name == tc.name, "%+v: %v", tc, e)
	}
	_, e := FcInterval(100, 0.0, 0.9, 1.0, 0.0)
	requireCondition(t, errors.Is(e, ErrNoValue), "no accepted point: %v", e)
}
