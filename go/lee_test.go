package physstats

import (
	"errors"
	"math"
	"testing"
)

// Given both fixture tables, when replayed, then all O/X values and error names match.
func TestGrossVitellsPGlobalTrialsFactorSidakPGlobalReplay(t *testing.T) {
	leeReplay[float64](t, 10)
	leeReplay[float32](t, 9)
}

func leeReplay[T Float](t *testing.T, globalRows int) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		call         func(replayCase) ([]T, error)
		rows, errors int
	}{
		{"gross_vitells_p_global", replay3(GrossVitellsPGlobal[T]), globalRows, 2},
		{"trials_factor", replay3(TrialsFactor[T]), 8, 2},
		{"sidak_p_global", replay2(SidakPGlobal[T]), 13, 4},
	} {
		report, err := replay(tc.name, tc.call)
		t.Logf("%s f32=%t: %+v", tc.name, is32[T](), report)
		if err != nil {
			t.Fatal(err)
		}
		requireCondition(t, report.rows == tc.rows && report.errorRows == tc.errors, "%s counts: %+v", tc.name, report)
	}
}

// Given nonnegative up-crossings, when evaluated, then the bound contains the local tail.
func TestGrossVitellsPGlobalAtLeastLocal(t *testing.T) {
	for _, q := range []float64{0, 1, 4, 9, 25} {
		local := checked[float64](t)(NormalSf(math.Sqrt(q)))
		global := checked[float64](t)(GrossVitellsPGlobal(q, 3, 1))
		requireCondition(t, global >= local, "q=%g: %g < %g", q, global, local)
		sameFloat(t, checked[float64](t)(GrossVitellsPGlobal(q, 0, 1)), local)
	}
}

// Given increasing up-crossings, when evaluated, then the trials factor rises from one.
func TestTrialsFactorRises(t *testing.T) {
	sameFloat(t, checked[float64](t)(TrialsFactor(9.0, 0, 1)), 1)
	last := 1.0
	for _, n := range []float64{1, 2, 5, 10} {
		v := checked[float64](t)(TrialsFactor(9.0, n, 1))
		requireCondition(t, v > last, "n=%g: %g <= %g", n, v, last)
		last = v
	}
}

// Given tiny or endpoint p-values, when Sidak runs, then precision and limits hold.
func TestSidakPGlobalSmallPAndLimits(t *testing.T) {
	v := checked[float64](t)(SidakPGlobal(1e-12, 100))
	want := 1e-10 * (1 - 99*1e-12/2)
	requireCondition(t, math.Abs((v-want)/want) < 1e-14, "tiny p: %g", v)
	requireCondition(t, math.Abs((v-1e-10)/1e-10) < 1e-10, "tiny p leading term: %g", v)
	sameFloat(t, checked[float64](t)(SidakPGlobal(1.0, 5)), 1)
	sameFloat(t, checked[float64](t)(SidakPGlobal(0.0, 5)), 0)
}

// Given a fixed local p, when trials increase, then Sidak increases.
func TestSidakPGlobalRisesWithTrials(t *testing.T) {
	last := 0.0
	for _, n := range []float64{1, 2, 10, 100} {
		v := checked[float64](t)(SidakPGlobal(0.01, n))
		requireCondition(t, v > last, "trials=%g: %g <= %g", n, v, last)
		last = v
	}
}

// Given invalid inputs, when checked, then errors.As identifies Rust's first argument.
func TestGrossVitellsPGlobalTrialsFactorSidakPGlobalInputRules(t *testing.T) {
	leeInputRules[float64](t, math.MaxFloat64)
	leeInputRules[float32](t, math.MaxFloat32)
}

func leeInputRules[T Float](t *testing.T, maxValue T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, f := range []func(T, T, T) (T, error){GrossVitellsPGlobal[T], TrialsFactor[T]} {
		for _, v := range []T{-1, nan, inf, -inf} {
			for _, tc := range []struct {
				q, n, ref T
				name      string
			}{
				{v, -1, -1, "q"}, {0, v, -1, "n_ref"}, {0, 0, v, "q_ref"},
			} {
				_, err := f(tc.q, tc.n, tc.ref)
				var input *InvalidInputError
				requireCondition(t, errors.As(err, &input) && input.Name == tc.name, "expected %s, got %v", tc.name, err)
			}
		}
	}
	for _, tc := range []struct {
		p, n T
		name string
	}{
		{-1, 0, "p_local"},
		{2, 0, "p_local"},
		{nan, 0, "p_local"},
		{inf, 0, "p_local"},
		{0.5, 0, "trials"},
		{0.5, nan, "trials"},
		{0.5, inf, "trials"},
	} {
		_, err := SidakPGlobal(tc.p, tc.n)
		var input *InvalidInputError
		requireCondition(t, errors.As(err, &input) && input.Name == tc.name, "expected %s, got %v", tc.name, err)
	}
	for _, call := range []func() (T, error){
		func() (T, error) { return GrossVitellsPGlobal(T(0), T(0), maxValue) },
		func() (T, error) { return TrialsFactor(T(0), T(1), maxValue) },
		func() (T, error) { return TrialsFactor(maxValue, T(0), T(0)) },
		func() (T, error) { return TrialsFactor(T(4), maxValue, T(4)) },
	} {
		_, err := call()
		var noValue *NoValueError
		requireCondition(t, errors.As(err, &noValue), "expected NoValue, got %v", err)
	}
}
