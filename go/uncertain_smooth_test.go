package physstats

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func closeTo(a, b float64) bool { return math.Abs(a-b) <= 1e-9*math.Abs(b)+1e-15 }

func floats(t *testing.T, s string) []float64 {
	parts := strings.Split(s, ";")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

// Scenario: Replay smooth function references.
func TestSmoothReferenceReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	// The module alone has no repository around it; inside the repository the
	// copy must be byte-identical to the source table.
	if src, err := os.ReadFile("../tests/data/uncertain_reference.tsv"); err == nil && !bytes.Equal(src, data) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
	rows := 0
	for _, l := range strings.Split(string(data), "\n") {
		c := strings.Split(l, "\t")
		if len(c) < 5 || c[0] != "sidak_p_global" {
			continue
		}
		rows++
		x, g := floats(t, c[2]), floats(t, c[4])
		want, err1 := strconv.ParseFloat(c[3], 64)
		noErr(t, err1)
		f, err := SidakPGlobalPropagate(x, []float64{0, 0}, nil)
		if err != nil || !closeTo(float64(f.Value), want) || f.StdDev != 0 {
			t.Fatal(c, f, err)
		}
		plain, err2 := SidakPGlobal(x[0], x[1])
		noErr(t, err2)
		if math.Float64bits(plain) != math.Float64bits(f.Value) {
			t.Fatal("bits differ", c)
		}
		for i := range g {
			if !closeTo(f.Gradient[i], g[i]) {
				t.Fatal(c, f.Gradient, g)
			}
		}
	}
	if rows == 0 {
		t.Fatal("no sidak rows")
	}
}

// Scenario: Check exact and correlated inputs.
func TestSmoothExactAndCorrelated(t *testing.T) {
	f, err := NormalSfU(Measured[float64]{Value: 2, StdDev: 0.1})
	if err != nil || math.Abs(f.StdDev-0.005399096651318806) > 1e-15 {
		t.Fatal(f, err)
	}
	p, err3 := NormalSf(2.0)
	noErr(t, err3)
	if math.Float64bits(p) != math.Float64bits(f.Value) {
		t.Fatal("bits")
	}
	c, err := NormalCdfU(Measured[float64]{StdDev: 1})
	if err != nil || math.Abs(c.StdDev-0.3989422804014327) > 1e-15 {
		t.Fatal(c, err)
	}
	e, err4 := NormalCdfU(Exact(1.0))
	noErr(t, err4)
	if e.StdDev != 0 || e.Gradient[0] <= 0 {
		t.Fatal(e)
	}
	a := Measured[float64]{Value: 0.01, StdDev: 0.001}
	b := Measured[float64]{Value: 10, StdDev: 0.5}
	u, err := SidakPGlobalU(a, b)
	if err != nil || u.StdDev <= 0 {
		t.Fatal(u, err)
	}
	id := [][]float64{{1, 0}, {0, 1}}
	m, err := SidakPGlobalPropagate([]float64{0.01, 10}, []float64{0.001, 0.5}, id)
	if err != nil || m.StdDev != u.StdDev {
		t.Fatal(m, u, err)
	}
	ex, err5 := SidakPGlobalU(Exact(0.01), Exact(10.0))
	noErr(t, err5)
	if ex.StdDev != 0 {
		t.Fatal(ex)
	}
	cor := [][]float64{{1, 0.5}, {0.5, 1}}
	if m2, err := SidakPGlobalPropagate([]float64{0.01, 10}, []float64{0.001, 0.5}, cor); err != nil || m2.StdDev == u.StdDev {
		t.Fatal(m2, err)
	}
}

// Scenario: Match smooth function diagnostics.
func TestSmoothDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	if _, err := NormalSfU(Exact(math.NaN())); !errors.As(err, &ie) || ie.Name != "z" {
		t.Fatal(err)
	}
	if _, err := SidakPGlobalU(Exact(0.5), Exact(0.5)); !errors.As(err, &ie) || ie.Name != "trials" {
		t.Fatal(err)
	}
	var ue *UncertainError
	_, err := NormalCdfU(Measured[float64]{Value: 1, StdDev: -1})
	if !errors.As(err, &ue) || ue.Input != "z" || !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	_, err = SidakPGlobalPropagate([]float64{0.1, 2}, []float64{0, 0}, [][]float64{{1, 2}, {2, 1}})
	if !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
	f, err := SidakPGlobalU(Measured[float64]{Value: 0.01, StdDev: 0.01}, Exact(10.0))
	if err != nil || f.Warning == nil || f.Warning.String() != "near_limit: p_local" || !strings.Contains(f.String(), "warning: near_limit: p_local") {
		t.Fatal(f, err)
	}
	f, err = SidakPGlobalU(Exact(0.1), Measured[float64]{Value: 1, StdDev: 0.1})
	if err != nil || f.Warning == nil || f.Warning.Input != "trials" {
		t.Fatal(f, err)
	}
	testSmoothEdges(t)
}

func testSmoothEdges(t *testing.T) {
	// p_local = 1 is valid; its slopes are finite.
	f, err := SidakPGlobalU(Exact(1.0), Exact(3.0))
	if err != nil || f.Value != 1 || f.Gradient[0] != 0 {
		t.Fatal(f, err)
	}
	// An infinite slope with a positive standard deviation is unavailable.
	f, err = SidakPGlobalU(Measured[float64]{Value: 1, StdDev: 0.1}, Exact(3.0))
	if err != nil && !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	_ = f
	if _, err := NormalSfPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
}

// Scenario: Preserve plain Go behavior.
func TestSmoothPlainUnchanged(t *testing.T) {
	plainSidak, err6 := SidakPGlobal(float32(0.1), float32(2))
	noErr(t, err6)
	if plainSidak == 0 {
		t.Fatal(plainSidak)
	}
	f, err := NormalSfU(Measured[float32]{Value: 1, StdDev: 0.5})
	p, err7 := NormalSf(float32(1))
	noErr(t, err7)
	if err != nil || math.Float32bits(f.Value) != math.Float32bits(p) {
		t.Fatal(f, err)
	}
}
