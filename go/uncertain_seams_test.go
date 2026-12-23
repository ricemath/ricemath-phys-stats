package physstats

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// refRows returns the rows of the reference table for one function.
func refRows(t *testing.T, fn string) [][]string {
	t.Helper()
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var out [][]string
	for _, l := range strings.Split(string(data), "\n") {
		c := strings.Split(l, "\t")
		if len(c) >= 5 && c[0] == fn {
			out = append(out, c)
		}
	}
	if len(out) == 0 {
		t.Fatal("no rows for", fn)
	}
	return out
}

// checkRow compares a Field with the reference value and gradient and the
// bits of the plain result.
func checkRow(t *testing.T, c []string, f Field[float64], err error, plain float64) {
	t.Helper()
	want, _ := strconv.ParseFloat(c[3], 64)
	g := floats(t, c[4])
	if err != nil || !closeTo(f.Value, want) || f.StdDev != 0 {
		t.Fatal(c, f, err)
	}
	if math.Float64bits(plain) != math.Float64bits(f.Value) {
		t.Fatal("bits differ", c)
	}
	for i := range g {
		if !closeTo(f.Gradient[i], g[i]) {
			t.Fatal(c, f.Gradient, g)
		}
	}
}

// Scenario: Replay all Go references.
func TestAsimovReferenceReplay(t *testing.T) {
	zero := []float64{0, 0, 0}
	for _, c := range refRows(t, "asimov_discovery_z") {
		x := floats(t, c[2])
		f, err := AsimovDiscoveryZPropagate(x, zero[:2], nil)
		p, _ := AsimovDiscoveryZ(x[0], x[1])
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "asimov_exclusion_z") {
		x := floats(t, c[2])
		f, err := AsimovExclusionZPropagate(x, zero[:2], nil)
		p, _ := AsimovExclusionZ(x[0], x[1])
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "asimov_discovery_z_unc") {
		x := floats(t, c[2])
		f, err := AsimovDiscoveryZUncPropagate(x, zero, nil)
		p, _ := AsimovDiscoveryZUnc(x[0], x[1], x[2])
		checkRow(t, c, f, err, p)
	}
}

// Scenario: Verify seam boundaries and linked inputs.
func TestAsimovUncBranchBoundary(t *testing.T) {
	// s = b/2 is the branch edge of the plain call; both sides agree.
	u := []float64{0.1, 0.1, 0.1}
	lo, _ := AsimovDiscoveryZUncPropagate([]float64{4.999999, 10, 2}, u, nil)
	hi, _ := AsimovDiscoveryZUncPropagate([]float64{5.000001, 10, 2}, u, nil)
	for i := range lo.Gradient {
		if math.Abs(lo.Gradient[i]-hi.Gradient[i]) > 1e-5 {
			t.Fatal(lo.Gradient, hi.Gradient)
		}
	}
	cor := [][]float64{{1, 0.9, 0}, {0.9, 1, 0}, {0, 0, 1}}
	a, _ := AsimovDiscoveryZUncPropagate([]float64{5, 10, 2}, u, cor)
	b, _ := AsimovDiscoveryZUncPropagate([]float64{5, 10, 2}, u, nil)
	if a.StdDev == b.StdDev {
		t.Fatal("correlation unused")
	}
}

// Scenario: Match all Rust diagnostics.
func TestAsimovDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	if _, err := AsimovDiscoveryZU(Exact(1.0), Exact(0.0)); !errors.As(err, &ie) || ie.Name != "b" {
		t.Fatal(err)
	}
	f, err := AsimovExclusionZU(Measured[float64]{Value: 1, StdDev: 1}, Exact(10.0))
	if err != nil || f.Warning == nil || f.Warning.Input != "s" {
		t.Fatal(f, err)
	}
	f, err = AsimovDiscoveryZUncU(Exact(3.0), Measured[float64]{Value: 10, StdDev: 6}, Exact(1.0))
	if err != nil || f.Warning == nil || f.Warning.Input != "b" {
		t.Fatal(f, err)
	}
	if _, err := AsimovDiscoveryZPropagate([]float64{1}, []float64{0}, nil); err == nil {
		t.Fatal("short slice")
	}
}
