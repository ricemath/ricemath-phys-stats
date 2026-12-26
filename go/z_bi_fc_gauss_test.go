package physstats

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type zbiRow struct{ args, vals []float64 }

func zbiRows(t *testing.T, kind string) []zbiRow {
	t.Helper()
	text := repoFile(t, "tests/data/z_bi_fc_gauss.tsv")
	var out []zbiRow
	for _, line := range strings.Split(string(text), "\n") {
		parts := strings.Split(line, "\t")
		if strings.HasPrefix(line, "#") || len(parts) != 3 || parts[0] != kind {
			continue
		}
		var r zbiRow
		for _, s := range strings.Split(parts[1], "|") {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			r.args = append(r.args, v)
		}
		for _, s := range strings.Fields(parts[2]) {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			r.vals = append(r.vals, v)
		}
		out = append(out, r)
	}
	if len(out) == 0 {
		t.Fatal("no rows of kind " + kind)
	}
	return out
}

func near(got, want, rtol float64) bool {
	return math.Abs(got-want) < rtol*math.Max(1, math.Abs(want))
}

// Given the zbi rows, when OnoffPBi and OnoffZBi run, then they match the reference.
func TestOnoffPBiZBiReplay(t *testing.T) {
	for _, r := range zbiRows(t, "zbi") {
		on, off, tau := uint32(r.args[0]), uint32(r.args[1]), r.args[2]
		p, err := OnoffPBi(on, off, tau)
		if err != nil || math.Abs(p-r.vals[0]) >= 1e-11*math.Max(math.Abs(r.vals[0]), math.SmallestNonzeroFloat64) {
			t.Fatalf("p %v: %v vs %v (%v)", r.args, p, r.vals[0], err)
		}
		z, err := OnoffZBi(on, off, tau)
		if on == 0 {
			if !errors.Is(err, ErrNoValue) {
				t.Fatalf("z %v: want NoValue, got %v", r.args, err)
			}
			continue
		}
		if err != nil || !near(z, r.vals[1], 1e-11) {
			t.Fatalf("z %v: %v vs %v (%v)", r.args, z, r.vals[1], err)
		}
	}
}

// Given the fcacc and fcint rows, when the functions run, then they match the reference.
func TestFcGaussReplay(t *testing.T) {
	for _, r := range zbiRows(t, "fcacc") {
		got, err := FcGaussAcceptance(r.args[0], r.args[1])
		if err != nil || !near(got[0], r.vals[0], 1e-10) || !near(got[1], r.vals[1], 1e-10) {
			t.Fatalf("acc %v: %v vs %v (%v)", r.args, got, r.vals, err)
		}
	}
	for _, r := range zbiRows(t, "fcint") {
		got, err := FcGaussInterval(r.args[0], r.args[1])
		if err != nil || !near(got[0], r.vals[0], 1e-9) || !near(got[1], r.vals[1], 1e-9) {
			t.Fatalf("int %v: %v vs %v (%v)", r.args, got, r.vals, err)
		}
	}
	got, err := FcGaussIntervalSigma(16.0, 2.0, 0.9)
	want, werr := FcGaussInterval(8.0, 0.9)
	if werr != nil {
		t.Fatalf("base interval: %v", werr)
	}
	if err != nil || !near(got[0], 2*want[0], 1e-12) || !near(got[1], 2*want[1], 1e-12) {
		t.Fatalf("sigma %v vs %v (%v)", got, want, err)
	}
}

// Given invalid inputs, when the functions run, then InvalidInputError names the input.
func TestZBiFcGaussInvalid(t *testing.T) {
	named := func(err error, name string) bool {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	for _, tau := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := OnoffPBi(3, 3, tau)
		_, err2 := OnoffZBi(3, 3, tau)
		if !named(err, "tau") || !named(err2, "tau") {
			t.Fatalf("tau %v: %v %v", tau, err, err2)
		}
	}
	if _, err := OnoffPBi(1_000_001, 3, 1.0); !named(err, "n_on") {
		t.Fatal(err)
	}
	if _, err := OnoffZBi(3, 1_000_001, 1.0); !named(err, "n_off") {
		t.Fatal(err)
	}
	if _, err := FcGaussAcceptance(-1.0, 0.9); !named(err, "m") {
		t.Fatal(err)
	}
	if _, err := FcGaussInterval(math.NaN(), 0.9); !named(err, "x") {
		t.Fatal(err)
	}
	if _, err := FcGaussInterval(1.0, 1.0); !named(err, "cl") {
		t.Fatal(err)
	}
	if _, err := FcGaussIntervalSigma(1.0, 0.0, 0.9); !named(err, "sigma") {
		t.Fatal(err)
	}
}
