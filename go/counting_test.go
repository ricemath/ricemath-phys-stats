package physstats

import (
	"math"
	"testing"
)

// Given observations and discovery thresholds, when evaluated, then signs, monotonicity and minimal counts hold.
func TestDiscoveryPValueLrDiscoveryZDiscoveryCountProperties(t *testing.T) {
	countingProperties[float64](t)
	countingProperties[float32](t)
	wide := checked[[2]float64](t)(DiscoveryPValue(10, 3.2))
	narrow := checked[[2]float32](t)(DiscoveryPValue(10, float32(3.2)))
	for i, v := range wide {
		requireCondition(t, math.Abs(float64(narrow[i])-v) <= 1e-5*math.Abs(v), "types: %v %v", wide, narrow)
	}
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

func countingProperties[T Float](t *testing.T) {
	t.Helper()
	p, z := T(math.Inf(1)), T(math.Inf(-1))
	for _, n := range []uint32{4, 6, 8, 10, 15} {
		v := checked[[2]T](t)(DiscoveryPValue(n, T(3.2)))
		requireCondition(t, v[0] < p && v[1] > z, "n=%d: %v", n, v)
		p, z = v[0], v[1]
	}
	sameFloat(t, checked[T](t)(LrDiscoveryZ(3, T(3))), T(0))
	for _, tc := range []struct {
		n uint32
		b T
	}{{0, 3}, {1, 3}, {2, 3.5}, {4, 3.2}, {10, 3.2}, {1, 4}, {6, 3}} {
		z := checked[T](t)(LrDiscoveryZ(tc.n, tc.b))
		requireCondition(t, (z < 0) == (T(tc.n) < tc.b), "sign: %+v %g", tc, z)
	}
	for _, b := range []T{1, 10, 100} {
		n := checked[uint32](t)(DiscoveryCount(b, T(5)))
		requireCondition(t, n >= 1, "count: %d", n)
		pass := checked[T](t)(PoissonSf(n, b))
		fail := checked[T](t)(PoissonSf(n-1, b))
		requireCondition(t, pass <= normalSf(T(5)) && fail > normalSf(T(5)), "b=%g n=%d p=%g previous=%g", b, n, pass, fail)
	}
}

// Given invalid inputs, when called, then the first invalid argument and error kind match Rust.
func TestClsValuesClsUpperLimitClsExpectedLimitsDiscoveryPValueLrDiscoveryZDiscoveryCountErrors(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		want string
		call func() error
	}{
		{"InvalidInput:n", func() error { _, e := ClsValues(1_000_001, nan, -1); return e }},
		{"InvalidInput:s", func() error { _, e := ClsValues(0, -1, nan); return e }},
		{"InvalidInput:s", func() error { _, e := ClsValues(0, 1e7, 1.0); return e }},
		{"InvalidInput:b", func() error { _, e := ClsValues(0, 0.0, nan); return e }},
		{"NoValue", func() error { _, e := ClsValues(0, 0.0, 1000.0); return e }},
		{"InvalidInput:n", func() error { _, e := ClsUpperLimit(1_000_001, -1.0, nan); return e }},
		{"InvalidInput:b", func() error { _, e := ClsUpperLimit(0, -1.0, nan); return e }},
		{"InvalidInput:cl", func() error { _, e := ClsUpperLimit(0, 0.0, nan); return e }},
		{"NoValue", func() error { _, e := ClsUpperLimit(0, 1000.0, 0.95); return e }},
		{"InvalidInput:b", func() error { _, e := ClsExpectedLimits(0.0, nan); return e }},
		{"NoValue", func() error { _, e := ClsExpectedLimits(1e7, 0.95); return e }},
		{"InvalidInput:n", func() error { _, e := DiscoveryPValue(0, nan); return e }},
		{"InvalidInput:b", func() error { _, e := LrDiscoveryZ(0, 0.0); return e }},
		{"NoValue", func() error { _, e := LrDiscoveryZ(1, math.SmallestNonzeroFloat64); return e }},
		{"InvalidInput:b", func() error { _, e := DiscoveryCount(0.0, nan); return e }},
		{"InvalidInput:z", func() error { _, e := DiscoveryCount(1.0, nan); return e }},
	} {
		requireCondition(t, errorMatches(tc.want, tc.call()), "want %s", tc.want)
	}
}
