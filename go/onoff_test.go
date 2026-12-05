package physstats

import (
	"errors"
	"math"
	"testing"
)

// Given both fixture tables, when replayed, then all values and error names match.
func TestLiMaZOnoffProfileBOnoffQReplay(t *testing.T) {
	onoffReplay[float64](t)
	onoffReplay[float32](t)
}

func onoffReplay[T Float](t *testing.T) {
	t.Helper()
	replayRow(t, "li_ma_z", func(c replayCase) ([]T, error) {
		v, err := LiMaZ(c.count(0), c.count(1), arg[T](c, 2))
		return []T{v}, err
	}, 15, 2)
	replayRow(t, "onoff_profile_b", onoffReplayCase(OnoffProfileB[T]), 11, 2)
	replayRow(t, "onoff_q", onoffReplayCase(OnoffQ[T]), 10, 1)
}

func onoffReplayCase[T Float](f func(uint32, uint32, T, T) (T, error)) func(replayCase) ([]T, error) {
	return func(c replayCase) ([]T, error) {
		v, err := f(c.count(0), c.count(1), arg[T](c, 2), arg[T](c, 3))
		return []T{v}, err
	}
}

// Given paired counts, when s=0, then Li-Ma equals the signed root of q.
func TestLiMaZEqualsSignedRootOfOnoffQ(t *testing.T) {
	for _, tc := range []struct {
		on, off uint32
		alpha   float64
	}{
		{15, 40, 0.25}, {100, 200, 0.4}, {50, 10, 1}, {3, 100, 0.1},
	} {
		z := checked[float64](t)(LiMaZ(tc.on, tc.off, tc.alpha))
		q := checked[float64](t)(OnoffQ(tc.on, tc.off, 1/tc.alpha, 0))
		root := math.Sqrt(q)
		if float64(tc.on)-tc.alpha*float64(tc.off) < 0 {
			root = -root
		}
		scale := math.Max(math.Abs(z), math.Abs(root))
		requireCondition(t, math.Abs(z-root) <= 1e-12*scale, "%+v: z=%g root=%g", tc, z, root)
	}
}

// Given the best nonnegative signal, when q is evaluated, then it vanishes.
func TestOnoffQAtBestSignalIsZero(t *testing.T) {
	s := 40.0 - 100.0/4
	q := checked[float64](t)(OnoffQ(40, 100, 4.0, s))
	requireCondition(t, q <= 1e-12, "best signal q=%g", q)
}

// Given interior profiles, when substituted into the score, then its residual vanishes.
func TestOnoffProfileBSolvesTheScore(t *testing.T) {
	for _, tc := range []struct {
		on, off uint32
		tau, s  float64
	}{
		{10, 20, 2, 3}, {0, 5, 1, 2}, {100, 1000, 10, 1e8},
	} {
		b := checked[float64](t)(OnoffProfileB(tc.on, tc.off, tc.tau, tc.s))
		requireCondition(t, b > 0, "profile=%g", b)
		onTerm, offTerm := float64(tc.on)/(tc.s+b), float64(tc.off)/b
		residual := onTerm - 1 + offTerm - tc.tau
		scale := math.Abs(onTerm) + 1 + math.Abs(offTerm) + math.Abs(tc.tau)
		requireCondition(t, math.Abs(residual) <= 1e-12*scale, "%+v: residual=%g", tc, residual)
	}
}

// Given excess, deficit or balance, when Li-Ma runs, then its sign follows the excess.
func TestLiMaZSignFollowsExcess(t *testing.T) {
	for _, tc := range []struct {
		on, off uint32
		alpha   float64
	}{
		{15, 40, 0.25}, {0, 10, 0.2}, {10, 0, 0.2}, {10, 20, 0.5}, {3, 100, 0.1}, {50, 10, 1}, {0, 0, 0.5},
	} {
		z := checked[float64](t)(LiMaZ(tc.on, tc.off, tc.alpha))
		excess := float64(tc.on) - tc.alpha*float64(tc.off)
		switch {
		case excess > 0:
			requireCondition(t, z > 0, "%+v: z=%g", tc, z)
		case excess < 0:
			requireCondition(t, z < 0, "%+v: z=%g", tc, z)
		default:
			sameFloat(t, z, 0)
		}
	}
}

// Given a large signal, when profiled, then the stable quadratic root stays positive.
func TestOnoffProfileBLargeSignalIsFinite(t *testing.T) {
	b := checked[float64](t)(OnoffProfileB(100, 1000, 10.0, 1e8))
	requireCondition(t, isFinite(b) && b > 0, "profile=%g", b)
}

// Given invalid counts and parameters, when checked, then validation follows argument order.
func TestLiMaZOnoffProfileBOnoffQInputRules(t *testing.T) {
	onoffInputRules[float64](t, math.MaxFloat64)
	onoffInputRules[float32](t, math.MaxFloat32)
}

func onoffInputRules[T Float](t *testing.T, maxValue T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, fn := range []struct {
		f    func(uint32, uint32, T, T) (T, error)
		name string
	}{
		{OnoffProfileB[T], "tau"}, {OnoffQ[T], "tau"},
		{func(on, off uint32, alpha, _ T) (T, error) { return LiMaZ(on, off, alpha) }, "alpha"},
	} {
		for _, tc := range []struct {
			on, off uint32
			p, s    T
			name    string
		}{
			{1_000_001, 1_000_001, 0, -1, "n_on"}, {0, 1_000_001, 0, -1, "n_off"},
			{0, 0, 0, -1, fn.name}, {0, 0, nan, -1, fn.name}, {0, 0, inf, -1, fn.name},
			{0, 0, 1, -1, "s"}, {0, 0, 1, inf, "s"},
		} {
			if fn.name == "alpha" && tc.name == "s" {
				continue
			}
			_, err := fn.f(tc.on, tc.off, tc.p, tc.s)
			var input *InvalidInputError
			requireCondition(t, errors.As(err, &input) && input.Name == tc.name, "expected %s got %v", tc.name, err)
		}
		p, signal := T(1), maxValue
		if fn.name == "alpha" {
			p = maxValue
		}
		_, err := fn.f(1, 1, p, signal)
		var noValue *NoValueError
		requireCondition(t, errors.As(err, &noValue), "expected NoValue got %v", err)
	}
}
