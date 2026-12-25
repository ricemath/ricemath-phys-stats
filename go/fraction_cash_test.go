package physstats

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func fcClose(got, want, rel, abs float64) bool {
	return math.Abs(got-want) <= abs+rel*math.Abs(want)
}

func fcFloats(t *testing.T, s string) []float64 {
	t.Helper()
	out := make([]float64, 0, 8)
	for _, f := range strings.Fields(s) {
		v, err := strconv.ParseFloat(f, 64)
		requireCondition(t, err == nil, "bad number %q", f)
		out = append(out, v)
	}
	return out
}

func fcCounts(t *testing.T, s string) []uint32 {
	t.Helper()
	out := make([]uint32, 0, 8)
	for _, v := range fcFloats(t, s) {
		out = append(out, uint32(v))
	}
	return out
}

func fcEval(t *testing.T, kind string, a []string) (got []float64, rel, abs float64, err error) {
	t.Helper()
	num := func(i int) float64 { return fcFloats(t, a[i])[0] }
	cnt := func(i int) uint32 { return uint32(num(i)) }
	rel, abs = 1e-10, 1e-14
	switch kind {
	case "beta_cdf":
		var x float64
		x, err = BetaCdf(num(0), num(1), num(2))
		got, rel = []float64{x}, 1e-9
	case "beta_quantile":
		var x float64
		x, err = BetaQuantile(num(0), num(1), num(2))
		got, rel = []float64{x}, 1e-12
	case "bayes":
		var x [2]float64
		x, err = FractionIntervalBayes(cnt(0), cnt(1), num(2), num(3), num(4))
		got, rel = x[:], 1e-11
	case "median":
		var x float64
		x, err = FractionMedianBayes(cnt(0), cnt(1), num(2), num(3))
		got, rel = []float64{x}, 1e-11
	case "exact":
		var x [2]float64
		x, err = FractionIntervalExact(cnt(0), cnt(1), num(2))
		got = x[:]
	case "wilson":
		var x [2]float64
		x, err = FractionIntervalWilson(cnt(0), cnt(1), num(2))
		got = x[:]
	default:
		return fcEvalCash(t, kind, a)
	}
	return got, rel, abs, err
}

func fcEvalCash(t *testing.T, kind string, a []string) (got []float64, rel, abs float64, err error) {
	t.Helper()
	num := func(i int) float64 { return fcFloats(t, a[i])[0] }
	switch kind {
	case "cash":
		var x float64
		x, err = Cash(fcCounts(t, a[0]), fcFloats(t, a[1]))
		got, rel, abs = []float64{x}, 1e-13, 1e-13
	case "cstat":
		var x float64
		x, err = Cstat(fcCounts(t, a[0]), fcFloats(t, a[1]))
		got, rel, abs = []float64{x}, 1e-13, 1e-13
	case "cstat_expected":
		var x [2]float64
		x, err = CstatExpected([]float64{num(0)})
		got, rel, abs = x[:], 1e-9, 1e-12
	case "wstat":
		var x float64
		x, err = Wstat(fcCounts(t, a[0]), fcCounts(t, a[1]), num(2), fcFloats(t, a[3]))
		got, rel, abs = []float64{x}, 1e-12, 1e-12
	default:
		t.Fatalf("unknown kind %s", kind)
	}
	return got, rel, abs, err
}

// Given the rows of tests/data/fraction_cash.tsv, when the Go functions run, then each agrees with the Rust tolerance.
func TestFractionCashReplay(t *testing.T) {
	seen := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/fraction_cash.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		parts := strings.Split(line, "\t")
		a := strings.Split(parts[1], "|")
		v := fcFloats(t, parts[2])
		got, rel, abs, err := fcEval(t, parts[0], a)
		requireCondition(t, err == nil && len(got) == len(v), "%s %v: %v", parts[0], a, err)
		for i := range v {
			requireCondition(t, fcClose(got[i], v[i], rel, abs), "%s %v: got %v want %v", parts[0], a, got[i], v[i])
		}
		seen++
	}
	requireCondition(t, seen >= 40, "rows %d", seen)
}

// Given one invalid input for each function, when it runs, then an InvalidInputError or NoValueError comes back.
func TestFractionCashErrors(t *testing.T) {
	_, e1 := BetaCdf(1.5, 1.0, 1.0)
	_, e2 := BetaQuantile(0.0, 1.0, 1.0)
	_, e3 := FractionIntervalBayes(5, 4, 0.9, 1.0, 1.0)
	_, e4 := FractionMedianBayes(1, 0, 1.0, 1.0)
	_, e5 := FractionIntervalExact(1, 2, 1.0)
	_, e6 := FractionIntervalWilson(1, 2, 0.0)
	_, e7 := Cash([]uint32{1}, []float64{0})
	_, e8 := Cstat([]uint32{1, 2}, []float64{1})
	_, e9 := CstatExpected([]float64{-1})
	_, e10 := Wstat([]uint32{1}, []uint32{}, 1.0, []float64{1})
	for i, e := range []error{e1, e2, e3, e4, e5, e6, e8, e9, e10} {
		requireCondition(t, errors.Is(e, ErrInvalidInput), "case %d: %v", i, e)
	}
	requireCondition(t, errorMatches("NoValue", e7), "no value: %v", e7)
	k, e := FractionIntervalExact[float32](0, 5, 0.683)
	requireCondition(t, e == nil && k[0] == 0 && k[1] > 0.3 && k[1] < 0.31, "f32 %v %v", k, e)
}
