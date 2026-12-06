package physstats

import (
	"math"
	"testing"
)

// Given both fixture tables, when replayed, then every O/X value and error matches.
func TestPoissonPmfPoissonCdfPoissonSfReplayF64AndF32(t *testing.T) {
	poissonReplay[float64](t, 24)
	poissonReplay[float32](t, 22)
}

func poissonReplay[T Float](t *testing.T, pmfRows int) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(uint32, T) (T, error)
		rows, errors int
	}{
		{"poisson_pmf", PoissonPmf[T], pmfRows, 5},
		{"poisson_cdf", PoissonCdf[T], 20, 3},
		{"poisson_sf", PoissonSf[T], 17, 3},
	} {
		report, err := replay[T](tc.name, func(c replayCase) ([]T, error) {
			v, callErr := tc.f(c.count(0), arg[T](c, 1))
			return []T{v}, callErr
		})
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		requireCondition(t, err == nil && report.rows == tc.rows && report.errorRows == tc.errors,
			"%s counts=%+v err=%v", tc.name, report, err)
		requireCondition(t, report.xRows > 0, "%s missing route X", tc.name)
	}
}

// Given means and counts across the mode, when tails are summed, then they complement.
func TestPoissonCdfPoissonSfSumsClose(t *testing.T) {
	for _, mu := range []float64{0.3, 4, 37.5, 1000} {
		for _, n := range []uint32{0, 1, 5, 30, 1000, 1200} {
			c := checked[float64](t)(PoissonCdf(n, mu))
			s := checked[float64](t)(PoissonSf(n+1, mu))
			requireCondition(t, math.Abs(c+s-1) <= 1e-13, "complement n=%d mu=%g", n, mu)
			if n > 0 {
				below := checked[float64](t)(PoissonCdf(n-1, mu))
				p := checked[float64](t)(PoissonPmf(n, mu))
				requireCondition(t, math.Abs(below+p-c) <= 1e-13*c, "cdf increment n=%d mu=%g", n, mu)
			}
		}
	}
}

// Given counts across the Stirling branch, when incremented, then p(n+1)=p(n)*mu/(n+1).
func TestPoissonPmfRecurrence(t *testing.T) {
	for _, mu := range []float64{2.5, 15.5, 400} {
		for n := uint32(1); n < 60; n++ {
			a := checked[float64](t)(PoissonPmf(n, mu)) * mu / float64(n+1)
			b := checked[float64](t)(PoissonPmf(n+1, mu))
			requireCondition(t, math.Abs(a-b) <= 1e-13*b, "n=%d mu=%g: %g %g", n, mu, a, b)
		}
	}
}

// Given a million events, when evaluated in float32, then the saddle-point digits survive.
func TestPoissonPmfLargeCountsInF32(t *testing.T) {
	p := checked[float32](t)(PoissonPmf(1_000_000, float32(1e6)))
	want := (1 - 1.0/12e6) / math.Sqrt(2*math.Pi*1e6)
	requireCondition(t, math.Abs(float64(p)-want) < 1e-5*want, "large count: %g", p)
}

// Given mean two, when compared with exp(-2)*2^k/k!, then PMF and both tails agree.
func TestPoissonPmfPoissonCdfPoissonSfSmallCasesByHand(t *testing.T) {
	f, cum := 1.0, 0.0
	for k := uint32(0); k < 30; k++ {
		if k > 0 {
			f *= 2 / float64(k)
		}
		p := f * math.Exp(-2)
		cum += p
		got := checked[float64](t)(PoissonPmf(k, 2.0))
		requireCondition(t, math.Abs(got-p) <= 1e-13*math.Abs(p), "pmf k=%d: %g", k, got)
		got = checked[float64](t)(PoissonCdf(k, 2.0))
		requireCondition(t, math.Abs(got-cum) <= 1e-14*math.Abs(cum), "cdf k=%d: %g", k, got)
		if k < 6 {
			got = checked[float64](t)(PoissonSf(k+1, 2.0))
			requireCondition(t, math.Abs(got-(1-cum)) <= 1e-13*math.Abs(1-cum), "sf k=%d: %g", k, got)
		}
	}
}

// Given boundary and invalid inputs, when called, then values and first-error details match Rust.
func TestPoissonPmfPoissonCdfPoissonSfEdgesAndInputs(t *testing.T) {
	poissonInputs[float64](t)
	poissonInputs[float32](t)
}

func poissonInputs[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		f        func(uint32, T) (T, error)
		n        uint32
		mu, want T
	}{
		{PoissonPmf[T], 0, 0, 1},
		{PoissonPmf[T], 3, 0, 0},
		{PoissonCdf[T], 0, 0, 1},
		{PoissonSf[T], 2, 0, 0},
		{PoissonSf[T], 0, 3, 1},
		{PoissonSf[T], 0, 0, 1},
		{PoissonPmf[T], 0, T(math.Copysign(0, -1)), 1},
	} {
		sameFloat(t, checked[T](t)(tc.f(tc.n, tc.mu)), tc.want)
	}
	for _, f := range []func(uint32, T) (T, error){PoissonPmf[T], PoissonCdf[T], PoissonSf[T]} {
		for _, tc := range []struct {
			n            uint32
			mu           T
			name, reason string
		}{
			{1_000_001, T(math.NaN()), "n", "must be at most 1e6"},
			{math.MaxUint32, 1, "n", "must be at most 1e6"},
			{1_000_001, 1, "n", "must be at most 1e6"},
			{1, -1, "mu", "must be at least 0"},
			{0, T(math.NaN()), "mu", "must be finite"},
			{0, T(math.Inf(1)), "mu", "must be finite"},
			{0, T(math.Inf(-1)), "mu", "must be finite"},
			{1, 10_000_001, "mu", "must be at most 1e7"},
		} {
			_, err := f(tc.n, tc.mu)
			requireInput(t, err, tc.name, tc.reason)
		}
		_, err := f(1_000_000, T(10_000_000))
		requireCondition(t, err == nil, "valid upper bounds: %v", err)
	}
}
