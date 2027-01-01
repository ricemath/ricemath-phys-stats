package physstats

import (
	"errors"
	"math"
	"testing"
)

// Scenario: Propagate measured inputs.
func TestUncertainPropagate(t *testing.T) {
	g, u := []float64{2, -3}, []float64{0.5, 0.25}
	f, err := Propagate(1.0, []string{"a", "b"}, g, u, nil, nil)
	if err != nil || math.Abs(float64(f.StdDev)-math.Sqrt(1+0.5625)) > 1e-15 {
		t.Fatal(f, err)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	f, err = Propagate(1.0, nil, g, u, r, nil)
	want := math.Sqrt(1 + 0.5625 + 2*(2*0.5)*(-3*0.25)*0.5)
	if err != nil || math.Abs(float64(f.StdDev)-want) > 1e-15 {
		t.Fatal(f, err)
	}
	var err1 error
	f, err1 = Propagate(1.0, nil, g, []float64{0, 0}, nil, nil)
	noErr(t, err1)
	if f.StdDev != 0 || len(f.Gradient) != 2 || f.Gradient[0] != 2 {
		t.Fatal(f)
	}
	if err := CheckCorrelation([][]float64{{1, 2}, {2, 1}}, 2); !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
}

func TestStdDevOfOverflowingTerms(t *testing.T) {
	if got := StdDevOf([]float64{1e200, 1}, []float64{0, 1}, nil); got != 1 {
		t.Fatalf("zero deviation term: got %g, want 1", got)
	}
	r := [][]float64{{1, -0.5}, {-0.5, 1}}
	if got := StdDevOf([]float64{1e200, 1e200}, []float64{1, 1}, r); got != 1e200 {
		t.Fatalf("negative correlation: got %g, want 1e200", got)
	}
	if got := StdDevOf([]float64{3, 4}, []float64{2, 1}, nil); got != math.Sqrt(52) {
		t.Fatalf("ordinary inputs: got %g, want %g", got, math.Sqrt(52))
	}
}

// Scenario: Reject invalid standard deviations.
func TestUncertainBadStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var ue *UncertainError
		if !errors.As(err, &ue) || !errors.Is(err, ErrBadStdDev) {
			t.Fatal(s, err)
		}
		_, err = Propagate(1.0, []string{"x"}, []float64{1}, []float64{s}, nil, nil)
		if !errors.As(err, &ue) || ue.Input != "x" {
			t.Fatal(err)
		}
	}
	if m, err := NewMeasured(float32(2), 0.5); err != nil || m.Value != 2 || Exact(3.0).StdDev != 0 {
		t.Fatal(m, err)
	}
}

// Scenario: Distinguish range warnings from errors.
func TestUncertainRange(t *testing.T) {
	w, err := CheckRange("mu", 1, 0.6, 0, 10)
	if err != nil || w == nil || w.String() != "near_limit: mu" {
		t.Fatal(w, err)
	}
	if w, err = CheckRange("mu", 5, 0.1, 0, 10); w != nil || err != nil {
		t.Fatal(w, err)
	}
	_, err = CheckRange("mu", -1, 0.1, 0, 10)
	var ie *InvalidInputError
	if !errors.As(err, &ie) || !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

// Scenario: Preserve complete gradients at corners.
func TestUncertainSeamResolved(t *testing.T) {
	u := []float64{1, 1}
	sides := [][]float64{{1, 0}, {3, 4}}
	f, err := ResolveSeam(2.0, "q", sides, u, nil, 0.01)
	if err != nil || f.Err != nil || f.Warning == nil || f.Warning.Input != "q" {
		t.Fatal(f, err)
	}
	if math.Abs(float64(f.StdDev)-5.01) > 1e-12 || math.Abs(float64(f.Gradient[1])-4*5.01/5) > 1e-12 {
		t.Fatal(f)
	}
	var err2 error
	f, err2 = ResolveSeam(2.0, "q", [][]float64{{0, 0}, {0, 0}}, u, nil, 0)
	noErr(t, err2)
	if f.Err != nil || f.StdDev != 0 || f.Warning == nil {
		t.Fatal(f)
	}
	var err3 error
	f, err3 = ResolveSeam(2.0, "q", [][]float64{{0, 0}}, u, nil, 0.5)
	noErr(t, err3)
	if f.Err == nil {
		t.Fatal("step above zero deviation must be unavailable")
	}
}

// Scenario: Handle discontinuous outputs.
func TestUncertainSeamUnavailable(t *testing.T) {
	f, err := ResolveSeam(2.0, "q", [][]float64{{1, 0}, {3, 4}}, []float64{1, 1}, nil, 0.06)
	if err != nil || f.Err == nil || !math.IsNaN(float64(f.StdDev)) {
		t.Fatal(f, err)
	}
	var ue *UncertainError
	if errors.As(f.Err, &ue) || !errors.Is(f.Err, ErrUnavailable) {
		t.Fatal(f.Err)
	}
	ok, err := Propagate(1.0, nil, []float64{1, 0}, []float64{1, 1}, nil, nil)
	if err != nil || ok.Err != nil {
		t.Fatal(ok, err)
	}
	bad, err4 := Propagate(1.0, nil, []float64{math.Inf(1), 0}, []float64{1, 1}, nil, nil)
	noErr(t, err4)
	if bad.Err == nil {
		t.Fatal("infinite slope must be unavailable")
	}
	masked, err5 := Propagate(1.0, nil, []float64{math.Inf(1), 1}, []float64{0, 1}, nil, nil)
	noErr(t, err5)
	if masked.Err != nil || masked.StdDev != 1 {
		t.Fatal(masked)
	}
}
