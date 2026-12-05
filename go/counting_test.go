package physstats

import (
	"math"
	"testing"
)

// Given both tables, when counting functions run, then all O/X values and errors match.
func TestDiscoveryPValueLrDiscoveryZDiscoveryCountReplayF64AndF32(t *testing.T) {
	countingReplay[float64](t)
	countingReplay[float32](t)
}

func countingReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(replayCase) ([]T, error)
		rows, errors int
	}{
		{"discovery_p_value", func(c replayCase) ([]T, error) {
			v, err := DiscoveryPValue(c.count(0), arg[T](c, 1))
			return v[:], err
		}, 29, 5},
		{"lr_discovery_z", func(c replayCase) ([]T, error) {
			v, err := LrDiscoveryZ(c.count(0), arg[T](c, 1))
			return []T{v}, err
		}, 15, 3},
		{"discovery_count", func(c replayCase) ([]T, error) {
			v, err := DiscoveryCount(arg[T](c, 0), arg[T](c, 1))
			return counts[T]([]uint32{v}), err
		}, 14, 3},
	} {
		report, err := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		requireCondition(t, err == nil && report.rows == tc.rows && report.errorRows == tc.errors,
			"%s: %+v %v", tc.name, report, err)
		requireCondition(t, report.xRows > 0, "%s missing X", tc.name)
	}
}

// Given increasing observations, when evaluated, then p falls and Z rises in both types.
func TestDiscoveryPValuePFallsAndZRises(t *testing.T) {
	countingMonotonicity[float64](t)
	countingMonotonicity[float32](t)
}

func countingMonotonicity[T Float](t *testing.T) {
	t.Helper()
	p, z := T(math.Inf(1)), T(math.Inf(-1))
	for _, n := range []uint32{4, 6, 8, 10, 15} {
		v, err := DiscoveryPValue(n, T(3.2))
		requireCondition(t, err == nil && v[0] < p && v[1] > z, "n=%d: %v %v", n, v, err)
		p, z = v[0], v[1]
	}
}

// Given counts around the background, when LR runs, then Z has the sign of n-b.
func TestLrDiscoveryZZeroOnBackgroundAndFollowsSign(t *testing.T) {
	countingSign[float64](t)
	countingSign[float32](t)
}

func countingSign[T Float](t *testing.T) {
	t.Helper()
	sameFloat(t, checked[T](t)(LrDiscoveryZ(3, T(3))), T(0))
	for _, tc := range []struct {
		n uint32
		b T
	}{{0, 3}, {1, 3}, {2, 3.5}, {4, 3.2}, {10, 3.2}, {1, 4}, {6, 3}} {
		z := checked[T](t)(LrDiscoveryZ(tc.n, tc.b))
		requireCondition(t, (z < 0) == (T(tc.n) < tc.b), "sign: %+v %g", tc, z)
	}
}

// Given a discovery threshold, when its count is found, then n passes and n-1 fails.
func TestDiscoveryCountIsTheSmallest(t *testing.T) {
	countingSmallest[float64](t)
	countingSmallest[float32](t)
}

func countingSmallest[T Float](t *testing.T) {
	t.Helper()
	for _, b := range []T{1, 10, 100} {
		p0 := checked[T](t)(NormalSf(T(5)))
		n, err := DiscoveryCount(b, T(5))
		requireCondition(t, err == nil && n >= 1, "count: %d %v", n, err)
		pass := checked[T](t)(PoissonSf(n, b))
		fail := checked[T](t)(PoissonSf(n-1, b))
		requireCondition(t, pass <= p0 && fail > p0, "b=%g n=%d p=%g previous=%g", b, n, pass, fail)
	}
}

// Given near-equal n and b, when LR runs, then it retains oracle digits.
func TestLrDiscoveryZNearEqualityKeepsDigits(t *testing.T) {
	_, rows, err := cases[float64]()
	requireCondition(t, err == nil, "fixtures: %v", err)
	for _, c := range rows {
		if c.fields[0] == "lr_discovery_z" && c.fields[1] == "1000_1000.5" {
			z := checked[float64](t)(LrDiscoveryZ(1000, 1000.5))
			requireCondition(t, math.Abs(z-c.oracle) <= 1e-10*math.Abs(c.oracle), "near equality: %g %g", z, c.oracle)
			return
		}
	}
	t.Fatal("missing near-equality case")
}

// Given a moderate count, when both types run, then p and Z agree.
func TestDiscoveryPValueF32AgreesWithF64(t *testing.T) {
	wide, err := DiscoveryPValue(10, 3.2)
	requireCondition(t, err == nil, "wide: %v", err)
	narrow, err := DiscoveryPValue(10, float32(3.2))
	requireCondition(t, err == nil, "narrow: %v", err)
	for i, v := range wide {
		requireCondition(t, math.Abs(float64(narrow[i])-v) <= 1e-5*math.Abs(v), "types: %v %v", wide, narrow)
	}
}

// Given invalid inputs and extreme tails, when called, then input order and NoValue match Rust.
func TestDiscoveryPValueLrDiscoveryZDiscoveryCountErrors(t *testing.T) {
	countingErrors[float64](t)
	countingErrors[float32](t)
}

func countingErrors[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	for _, tc := range []struct {
		n    uint32
		b    T
		want string
	}{
		{0, nan, "InvalidInput:n"},
		{1_000_001, nan, "InvalidInput:n"},
		{1, 0, "InvalidInput:b"},
		{1, nan, "InvalidInput:b"},
		{1, 1e7 + 1, "InvalidInput:b"},
		{1, 1000, "NoValue"},
		{1000, 1, "NoValue"},
	} {
		_, err := DiscoveryPValue(tc.n, tc.b)
		requireCondition(t, errorMatches(tc.want, err), "p: %s %v", tc.want, err)
	}
	for _, tc := range []struct {
		n    uint32
		b    T
		want string
	}{
		{1_000_001, nan, "InvalidInput:n"},
		{0, 0, "InvalidInput:b"},
		{0, 1e7 + 1, "InvalidInput:b"},
		{1, T(math.SmallestNonzeroFloat64), "NoValue"},
	} {
		if is32[T]() && tc.b <= 0 && tc.n == 1 {
			tc.want = "InvalidInput:b"
		}
		_, err := LrDiscoveryZ(tc.n, tc.b)
		requireCondition(t, errorMatches(tc.want, err), "lr: %s %v", tc.want, err)
	}
	for _, tc := range []struct {
		b, z T
		want string
	}{
		{0, nan, "InvalidInput:b"},
		{1e7 + 1, nan, "InvalidInput:b"},
		{1, 0, "InvalidInput:z"},
		{1, nan, "InvalidInput:z"},
		{1e7, 5, "NoValue"},
	} {
		_, err := DiscoveryCount(tc.b, tc.z)
		requireCondition(t, errorMatches(tc.want, err), "count: %s %v", tc.want, err)
	}
}

// Given the series interval, when g runs, then it agrees with log1p(x)-x.
func TestLrDiscoveryZGSeriesMatchesLn1p(t *testing.T) {
	for _, x := range []float64{-0.5, -0.4, -0.1, 0.05, 0.3, 0.5} {
		want := math.Log1p(x) - x
		requireCondition(t, math.Abs((countingG(x)-want)/want) < 1e-13, "g(%g)", x)
	}
}
