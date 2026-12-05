package physstats

import (
	"math"
	"testing"
)

// Given both fixture tables, when all six functions run, then every O/X row and error matches.
func TestClsValuesClsUpperLimitClsExpectedLimitsDiscoveryPValueLrDiscoveryZDiscoveryCountReplay(t *testing.T) {
	clsCountingReplay[float64](t)
	clsCountingReplay[float32](t)
}

func clsCountingReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func(replayCase) ([]T, error)
	}{
		{"cls_values", 30, 3, func(c replayCase) ([]T, error) {
			v, e := ClsValues(c.count(0), arg[T](c, 1), arg[T](c, 2))
			return v[:], e
		}},
		{"cls_upper_limit", 12, 2, func(c replayCase) ([]T, error) {
			v, e := ClsUpperLimit(c.count(0), arg[T](c, 1), arg[T](c, 2))
			return []T{v}, e
		}},
		{"cls_expected_limits", 32, 2, func(c replayCase) ([]T, error) { v, e := ClsExpectedLimits(arg[T](c, 0), arg[T](c, 1)); return v[:], e }},
		{"discovery_p_value", 29, 5, func(c replayCase) ([]T, error) { v, e := DiscoveryPValue(c.count(0), arg[T](c, 1)); return v[:], e }},
		{"lr_discovery_z", 15, 3, func(c replayCase) ([]T, error) { v, e := LrDiscoveryZ(c.count(0), arg[T](c, 1)); return []T{v}, e }},
		{"discovery_count", 14, 3, func(c replayCase) ([]T, error) {
			v, e := DiscoveryCount(arg[T](c, 0), arg[T](c, 1))
			return counts[T]([]uint32{v}), e
		}},
	} {
		r, e := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		requireCondition(t, e == nil && r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v %v", tc.name, r, e)
		requireCondition(t, tc.name == "cls_expected_limits" || r.xRows > 0, "%s missing X", tc.name)
	}
}

// Given counts and backgrounds, when CLs runs, then monotonicity, closed forms and limit equations hold.
func TestClsValuesClsUpperLimitClsExpectedLimitsProperties(t *testing.T) {
	clsProperties[float64](t)
	clsProperties[float32](t)
	wide := checked[float64](t)(ClsUpperLimit(3, 2.0, 0.95))
	narrow := checked[float32](t)(ClsUpperLimit(3, float32(2), 0.95))
	requireCondition(t, math.Abs(float64(narrow)-wide) <= 1e-4*wide, "types: %g %g", wide, narrow)
}

func clsProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []uint32{0, 3, 10} {
		for _, b := range []T{0, 1, 10} {
			v := checked[[3]T](t)(ClsValues(n, T(0), b))
			sameFloat(t, v[2], T(1))
			for _, s := range []T{2, 5, 10, 20} {
				next := checked[[3]T](t)(ClsValues(n, s, b))
				requireCondition(t, next[2] < v[2], "monotonicity: %v %v", v, next)
				v = next
			}
		}
		for _, cl := range []T{0.5, 0.9, 0.95, 0.99} {
			up := checked[T](t)(ClsUpperLimit(n, T(2), cl))
			v := checked[[3]T](t)(ClsValues(n, up, T(2)))
			requireCondition(t, abs(v[2]-(1-cl)) <= 16*epsilon[T](), "equation: %v", v)
		}
	}
	for _, cl := range []T{0.5, 0.9, 0.95, 0.99} {
		for _, b := range []T{0, 1, 3, 10} {
			up := checked[T](t)(ClsUpperLimit(0, b, cl))
			want := -ln(1 - cl)
			requireCondition(t, abs(up-want) <= 8*epsilon[T]()*want, "closed form: %g %g", up, want)
		}
	}
	for _, b := range []T{3, 10} {
		bands := checked[[5]T](t)(ClsExpectedLimits(b, T(0.95)))
		for i := 1; i < len(bands); i++ {
			requireCondition(t, bands[i-1] < bands[i], "bands: %v", bands)
		}
	}
}
