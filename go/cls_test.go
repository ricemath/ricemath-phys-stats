package physstats

import (
	"errors"
	"math"
	"testing"
)

// Given both tables, when the CLs functions run, then O/X values and errors match.
func TestClsValuesClsUpperLimitClsExpectedLimitsReplayF64AndF32(t *testing.T) {
	clsReplay[float64](t)
	clsReplay[float32](t)
}

func clsReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(replayCase) ([]T, error)
		rows, errors int
	}{
		{"cls_values", func(c replayCase) ([]T, error) {
			v, err := ClsValues(c.count(0), arg[T](c, 1), arg[T](c, 2))
			return v[:], err
		}, 30, 3},
		{"cls_upper_limit", func(c replayCase) ([]T, error) {
			v, err := ClsUpperLimit(c.count(0), arg[T](c, 1), arg[T](c, 2))
			return []T{v}, err
		}, 12, 2},
		{"cls_expected_limits", func(c replayCase) ([]T, error) {
			v, err := ClsExpectedLimits(arg[T](c, 0), arg[T](c, 1))
			return v[:], err
		}, 32, 2},
	} {
		report, err := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), report)
		requireCondition(t, err == nil && report.rows == tc.rows && report.errorRows == tc.errors,
			"%s: %+v %v", tc.name, report, err)
		if tc.name != "cls_expected_limits" {
			requireCondition(t, report.xRows > 0, "%s missing X", tc.name)
		}
	}
}

// Given increasing signals, when CLs is evaluated, then it starts at one and falls.
func TestClsValuesZeroSignalAndMonotonicity(t *testing.T) {
	clsSignals[float64](t)
	clsSignals[float32](t)
}

func clsSignals[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []uint32{0, 3, 10} {
		for _, b := range []T{0, 1, 10} {
			v, err := ClsValues(n, T(0), b)
			requireCondition(t, err == nil && v[2] == 1, "zero signal: %v %v", v, err)
			last := v[2]
			for _, s := range []T{2, 5, 10, 20} {
				v, err = ClsValues(n, s, b)
				requireCondition(t, err == nil && v[2] < last, "monotonicity: %v %v", v, err)
				last = v[2]
			}
		}
	}
}

// Given zero events, when limits are solved, then they equal -ln(1-cl).
func TestClsUpperLimitZeroCountClosedForm(t *testing.T) {
	clsZeroCount[float64](t)
	clsZeroCount[float32](t)
}

func clsZeroCount[T Float](t *testing.T) {
	t.Helper()
	for _, cl := range []T{0.5, 0.9, 0.95, 0.99} {
		want := -ln(1 - cl)
		for _, b := range []T{0, 1, 3, 10} {
			up := checked[T](t)(ClsUpperLimit(0, b, cl))
			requireCondition(t, abs(up-want) <= 8*epsilon[T]()*want, "closed form: %g %g", up, want)
		}
	}
}

// Given observed counts, when a limit is substituted, then CLs equals 1-cl.
func TestClsUpperLimitSolvesClsEquation(t *testing.T) {
	for _, n := range []uint32{0, 3, 10} {
		for _, cl := range []float64{0.5, 0.9, 0.95, 0.99} {
			up := checked[float64](t)(ClsUpperLimit(n, 2.0, cl))
			v, err := ClsValues(n, up, 2.0)
			requireCondition(t, err == nil && math.Abs(v[2]-(1-cl)) <= 1e-13, "equation: %v %v", v, err)
		}
	}
}

// Given background quantiles, when limits run, then bands rise in both types.
func TestClsExpectedLimitsRise(t *testing.T) {
	clsBands[float64](t)
	clsBands[float32](t)
}

func clsBands[T Float](t *testing.T) {
	t.Helper()
	for _, b := range []T{3, 10} {
		bands, err := ClsExpectedLimits(b, T(0.95))
		requireCondition(t, err == nil, "bands: %v", err)
		for i := 1; i < len(bands); i++ {
			requireCondition(t, bands[i-1] < bands[i], "bands: %v", bands)
		}
	}
}

// Given a moderate count, when both float types run, then limits agree.
func TestClsUpperLimitFloatTypesAgree(t *testing.T) {
	wide := checked[float64](t)(ClsUpperLimit(3, 2.0, 0.95))
	narrow := checked[float32](t)(ClsUpperLimit(3, float32(2), 0.95))
	requireCondition(t, math.Abs(float64(narrow)-wide) <= 1e-4*wide, "types: %g %g", wide, narrow)
}

// Given invalid or unrepresentable inputs, when called, then first-error kind/name match Rust.
func TestClsValuesClsUpperLimitClsExpectedLimitsInputOrderAndNoValue(t *testing.T) {
	clsInputs[float64](t)
	clsInputs[float32](t)
}

func clsInputs[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	for _, tc := range []struct {
		n    uint32
		s, b T
		name string
	}{
		{1_000_001, nan, -1, "n"},
		{0, -1, nan, "s"},
		{0, 1e7, 1, "s"},
		{0, nan, -1, "s"},
		{0, 0, nan, "b"},
		{0, 0, -1, "b"},
		{0, T(math.Inf(1)), 0, "s"},
		{0, 0, T(math.Inf(1)), "b"},
	} {
		_, err := ClsValues(tc.n, tc.s, tc.b)
		var input *InvalidInputError
		requireCondition(t, errors.As(err, &input) && input.Name == tc.name, "input: %v", err)
	}
	for _, tc := range []struct {
		n     uint32
		b, cl T
		want  string
	}{
		{1_000_001, -1, nan, "InvalidInput:n"},
		{0, -1, nan, "InvalidInput:b"},
		{0, 0, nan, "InvalidInput:cl"},
		{0, 0, 0, "InvalidInput:cl"},
		{0, 0, 1, "InvalidInput:cl"},
		{0, 1000, 0.95, "NoValue"},
	} {
		_, err := ClsUpperLimit(tc.n, tc.b, tc.cl)
		requireCondition(t, errorMatches(tc.want, err), "upper: %s %v", tc.want, err)
	}
	for _, tc := range []struct {
		b, cl T
		want  string
	}{
		{0, nan, "InvalidInput:b"},
		{1e7 + 1, nan, "InvalidInput:b"},
		{1, 1, "InvalidInput:cl"},
		{1e7, 0.95, "NoValue"},
	} {
		_, err := ClsExpectedLimits(tc.b, tc.cl)
		requireCondition(t, errorMatches(tc.want, err), "expected: %s %v", tc.want, err)
	}
	_, err := ClsValues(0, T(0), T(1000))
	requireCondition(t, errors.Is(err, ErrNoValue), "underflow: %v", err)
}
