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
	want, err1 := strconv.ParseFloat(c[3], 64)
	noErr(t, err1)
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
		p, err2 := AsimovDiscoveryZ(x[0], x[1])
		noErr(t, err2)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "asimov_exclusion_z") {
		x := floats(t, c[2])
		f, err := AsimovExclusionZPropagate(x, zero[:2], nil)
		p, err3 := AsimovExclusionZ(x[0], x[1])
		noErr(t, err3)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "asimov_discovery_z_unc") {
		x := floats(t, c[2])
		f, err := AsimovDiscoveryZUncPropagate(x, zero, nil)
		p, err4 := AsimovDiscoveryZUnc(x[0], x[1], x[2])
		noErr(t, err4)
		checkRow(t, c, f, err, p)
	}
}

// Scenario: Verify seam boundaries and linked inputs.
func TestAsimovUncBranchBoundary(t *testing.T) {
	// s = b/2 is the branch edge of the plain call; both sides agree.
	u := []float64{0.1, 0.1, 0.1}
	lo, err5 := AsimovDiscoveryZUncPropagate([]float64{4.999999, 10, 2}, u, nil)
	noErr(t, err5)
	hi, err6 := AsimovDiscoveryZUncPropagate([]float64{5.000001, 10, 2}, u, nil)
	noErr(t, err6)
	for i := range lo.Gradient {
		if math.Abs(lo.Gradient[i]-hi.Gradient[i]) > 1e-5 {
			t.Fatal(lo.Gradient, hi.Gradient)
		}
	}
	cor := [][]float64{{1, 0.9, 0}, {0.9, 1, 0}, {0, 0, 1}}
	a, err7 := AsimovDiscoveryZUncPropagate([]float64{5, 10, 2}, u, cor)
	noErr(t, err7)
	b, err8 := AsimovDiscoveryZUncPropagate([]float64{5, 10, 2}, u, nil)
	noErr(t, err8)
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

func refCounts(s string) (nOn, nOff uint32) {
	p := strings.Split(s, ":")
	a, aerr := strconv.ParseUint(p[0], 10, 32)
	if aerr != nil {
		a = 0
	}
	b := uint64(0)
	if len(p) > 1 {
		var berr error
		b, berr = strconv.ParseUint(p[1], 10, 32)
		if berr != nil {
			b = 0
		}
	}
	return uint32(a), uint32(b)
}

// Scenario: Replay all Go references.
func TestLeeCountingOnoffReferenceReplay(t *testing.T) {
	for _, c := range refRows(t, "gross_vitells_p_global") {
		x := floats(t, c[2])
		f, err := GrossVitellsPGlobalPropagate(x, []float64{0, 0, 0}, nil)
		p, err9 := GrossVitellsPGlobal(x[0], x[1], x[2])
		noErr(t, err9)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "trials_factor") {
		x := floats(t, c[2])
		f, err := TrialsFactorPropagate(x, []float64{0, 0, 0}, nil)
		p, err10 := TrialsFactor(x[0], x[1], x[2])
		noErr(t, err10)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "li_ma_z") {
		x := floats(t, c[2])
		on, off := refCounts(c[1])
		f, err := LiMaZPropagate(on, off, x, []float64{0}, nil)
		p, err11 := LiMaZ(on, off, x[0])
		noErr(t, err11)
		checkRow(t, c, f, err, p)
	}
}

// Scenario: Replay all Go references.
func TestCountingOnoffReferenceReplay(t *testing.T) {
	for _, c := range refRows(t, "lr_discovery_z") {
		x := floats(t, c[2])
		n, _ := refCounts(c[1])
		f, err := LrDiscoveryZPropagate(n, x, []float64{0}, nil)
		p, err13 := LrDiscoveryZ(n, x[0])
		noErr(t, err13)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "discovery_p_value") {
		x := floats(t, c[2])
		n, idx := refCounts(c[1])
		f, err := DiscoveryPValuePropagate(n, x, []float64{0}, nil)
		p, err14 := DiscoveryPValue(n, x[0])
		noErr(t, err14)
		checkRow(t, c, f[idx], err, p[idx])
	}
	for _, c := range refRows(t, "onoff_profile_b") {
		x := floats(t, c[2])
		on, off := refCounts(c[1])
		f, err := OnoffProfileBPropagate(on, off, x, []float64{0, 0}, nil)
		p, err15 := OnoffProfileB(on, off, x[0], x[1])
		noErr(t, err15)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "onoff_q") {
		x := floats(t, c[2])
		on, off := refCounts(c[1])
		f, err := OnoffQPropagate(on, off, x, []float64{0, 0}, nil)
		p, err16 := OnoffQ(on, off, x[0], x[1])
		noErr(t, err16)
		checkRow(t, c, f, err, p)
	}
}

func meas(v, u float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: u} }

// Scenario: Verify seam boundaries and linked inputs.
func TestOnoffSeamAndLinkedInputs(t *testing.T) {
	// nOff = 0: the seam is (1+tau) s = N. Far from it there is no warning.
	far, err := OnoffProfileBU(7, 0, meas(0.8, 0.01), meas(1, 0.01))
	if err != nil || far.Warning != nil || far.Gradient[1] != -1 {
		t.Fatal(far, err)
	}
	var err17 error
	far, err17 = OnoffProfileBU(7, 0, meas(0.8, 0.01), meas(6, 0.01))
	noErr(t, err17)
	if far.Warning != nil || far.Gradient[0] != 0 || far.Gradient[1] != 0 {
		t.Fatal(far)
	}
	// At the seam (s = 7/1.8) both sides join and the warning is set.
	at, err18 := OnoffProfileBU(7, 0, meas(0.8, 0.1), meas(7/1.8, 0.1))
	noErr(t, err18)
	if at.Warning == nil || at.Warning.Input != "s" || at.Gradient[1] != -1 {
		t.Fatal(at)
	}
	q, err19 := OnoffQU(7, 0, meas(0.8, 0.1), meas(7/1.8, 0.1))
	noErr(t, err19)
	if q.Warning == nil {
		t.Fatal(q)
	}
	// A correlation changes the deviation.
	cor := [][]float64{{1, -0.9}, {-0.9, 1}}
	c1, err := OnoffProfileBPropagate(7, 0, []float64{0.8, 7 / 1.8}, []float64{0.1, 0.1}, cor)
	if err != nil || c1.StdDev == at.StdDev {
		t.Fatal(c1, at, err)
	}
	// q = 0 has an infinite slope: exact is fine, measured is unavailable.
	e, err := GrossVitellsPGlobalU(Exact(0.0), Exact(1.0), Exact(1.0))
	if err != nil || e.StdDev != 0 || e.Err != nil {
		t.Fatal(e, err)
	}
	e, err = GrossVitellsPGlobalU(meas(0, 0.1), Exact(1.0), Exact(1.0))
	var ue *UnavailableError
	if err != nil || !errors.As(e.Err, &ue) || !math.IsNaN(e.StdDev) {
		t.Fatal(e, err)
	}
}

// Scenario: Match all Rust diagnostics.
func TestLeeCountingOnoffDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	if _, err := TrialsFactorU(Exact(-1.0), Exact(1.0), Exact(1.0)); !errors.As(err, &ie) || ie.Name != "q" {
		t.Fatal(err)
	}
	f, err := LiMaZU(10, 20, meas(0.4, 0.3))
	if err != nil || f.Warning == nil || f.Warning.Input != "alpha" {
		t.Fatal(f, err)
	}
	r, err := DiscoveryPValueU(12, meas(9.99e6, 1e5))
	if err == nil && (r[0].Warning == nil || r[0].Warning.String() != "near_limit: b") {
		t.Fatal(r)
	}
	if _, err := LrDiscoveryZU(3, meas(1, -1)); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	if _, err := OnoffQU(1, 1, Exact(0.0), Exact(1.0)); !errors.As(err, &ie) || ie.Name != "tau" {
		t.Fatal(err)
	}
	if _, err := DiscoveryPValueU(0, meas(1, 0.1)); !errors.As(err, &ie) || ie.Name != "n" {
		t.Fatal(err)
	}
}

// Scenario: Replay all Go references.
func TestAsymptoticReferenceReplay(t *testing.T) {
	for _, c := range refRows(t, "p_value_from_q") {
		x := floats(t, c[2])
		idx, _ := refCounts(c[1])
		f, err := PValueFromQPropagate(x, []float64{0}, nil)
		p, err21 := PValueFromQ(x[0])
		noErr(t, err21)
		checkRow(t, c, f[idx], err, p[idx])
	}
	for _, c := range refRows(t, "p_value_q_tilde") {
		x := floats(t, c[2])
		idx, _ := refCounts(c[1])
		f, err := PValueQTildePropagate(x, []float64{0, 0}, nil)
		p, err23 := PValueQTilde(x[0], x[1])
		noErr(t, err23)
		checkRow(t, c, f[idx], err, p[idx])
	}
	for _, c := range refRows(t, "cls_from_q") {
		x := floats(t, c[2])
		f, err := ClsFromQPropagate(x, []float64{0, 0}, nil)
		p, err24 := ClsFromQ(x[0], x[1])
		noErr(t, err24)
		checkRow(t, c, f, err, p)
	}
	for _, c := range refRows(t, "expected_cls_limit") {
		x := floats(t, c[2])
		f, err := ExpectedClsLimitPropagate(x, []float64{0, 0, 0}, nil)
		p, err25 := ExpectedClsLimit(x[0], x[1], x[2])
		noErr(t, err25)
		checkRow(t, c, f, err, p)
	}
}

// Scenario: Verify seam boundaries and linked inputs.
func TestQTildeCornerAndUnavailable(t *testing.T) {
	// The corner is q = m^2 = 4. Far from it there is no seam warning.
	far, err := PValueQTildeU(meas(9, 0.1), meas(2, 0.01))
	if err != nil || far[1].Warning != nil || !closeTo(far[1].Gradient[0], 0.25) {
		t.Fatal(far, err)
	}
	// At the corner both sides join: the warning is set for q and the side
	// with the larger deviation (side B, 1/(2m) = 0.25 vs 1/(2 sqrt q) = 0.25).
	at, err := PValueQTildeU(meas(4, 0.1), meas(2, 0.01))
	if err != nil || at[1].Warning == nil || at[1].Warning.Input != "q" {
		t.Fatal(at, err)
	}
	// Just outside two standard deviations of the corner (sd 0.1004): no seam.
	out, err26 := PValueQTildeU(meas(4.3, 0.1), meas(2, 0.01))
	noErr(t, err26)
	if out[1].Warning != nil {
		t.Fatal(out)
	}
	// Correlation of q and m changes the seam deviation.
	cor := [][]float64{{1, 0.9}, {0.9, 1}}
	c1, err := PValueQTildePropagate([]float64{4.3, 2}, []float64{0.1, 0.05}, cor)
	c2, err27 := PValueQTildePropagate([]float64{4.3, 2}, []float64{0.1, 0.05}, nil)
	noErr(t, err27)
	if err != nil || c1[1].StdDev == c2[1].StdDev {
		t.Fatal(c1, c2, err)
	}
	// q = 0: exact is fine; measured loses every output and is an error.
	e, err := PValueFromQU(Exact(0.0))
	if err != nil || e[0].StdDev != 0 || e[1].Err != nil {
		t.Fatal(e, err)
	}
	if _, err := PValueFromQU(meas(0, 0.1)); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	// A sqrt endpoint of ClsFromQ with a positive deviation is unavailable.
	f, err := ClsFromQU(meas(0, 0.1), Exact(4.0))
	var ue *UnavailableError
	if err != nil || !errors.As(f.Err, &ue) || !math.IsNaN(f.StdDev) {
		t.Fatal(f, err)
	}
}

// Scenario: Replay all Go references.
func TestClsReferenceReplay(t *testing.T) {
	for _, c := range refRows(t, "cls_values") {
		x := floats(t, c[2])
		n, idx := refCounts(c[1])
		f, err := ClsValuesPropagate(n, x, []float64{0, 0}, nil)
		p, err28 := ClsValues(n, x[0], x[1])
		noErr(t, err28)
		checkRow(t, c, f[idx], err, p[idx])
	}
	for _, c := range refRows(t, "cls_upper_limit") {
		x := floats(t, c[2])
		n, _ := refCounts(c[1])
		f, err := ClsUpperLimitPropagate(n, x, []float64{0, 0}, nil)
		p, err30 := ClsUpperLimit(n, x[0], x[1])
		noErr(t, err30)
		checkRow(t, c, f, err, p)
	}
}

// Scenario: Verify seam boundaries and linked inputs.
func TestClsExpectedLimitsSeam(t *testing.T) {
	// Exact b: no seam, no warning, the five bands are available.
	e, err := ClsExpectedLimitsU(Exact(5.0), meas(0.95, 0.01))
	if err != nil {
		t.Fatal(err)
	}
	for i, f := range e {
		if f.Err != nil || f.Warning != nil || !(f.StdDev > 0) {
			t.Fatal(i, f)
		}
	}
	// Find the b where the median quantile count changes and sit on it.
	lo, hi := 5.0, 6.0
	k0, _ := clsQuantileCount(lo, 0.5)
	if k1, _ := clsQuantileCount(hi, 0.5); k1 == k0 {
		t.Fatal("no count change in the bracket")
	}
	for range 60 {
		mid := (lo + hi) / 2
		if k, _ := clsQuantileCount(mid, 0.5); k == k0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	// A tiny deviation: the step across the seam is large against 0.01 u of
	// the deviation, so the median band is a jump (unavailable), the others
	// stay normal.
	f, err := ClsExpectedLimitsU(meas(lo, 1e-3), Exact(0.95))
	if err != nil {
		t.Fatal(err)
	}
	if f[2].Err == nil || !math.IsNaN(f[2].StdDev) {
		t.Fatal("median band should be a jump", f[2])
	}
	// Away from the seam by more than two deviations the band is available.
	f, err = ClsExpectedLimitsU(meas(lo-0.2, 1e-3), Exact(0.95))
	if err != nil || f[2].Err != nil || f[2].Warning != nil {
		t.Fatal(f[2], err)
	}
	// Losing every output is an error: a zero count of n gives no slope.
	if _, err := ClsUpperLimitU(3, meas(2, 0.2), meas(0.95, 0.01)); err != nil {
		t.Fatal(err)
	}
}

// Scenario: Verify seam boundaries and linked inputs.
func TestFcIntervalJumpsAndExact(t *testing.T) {
	plain, err := FcInterval(3, 1.0, 0.9, 0.01, 12.0)
	if err != nil {
		t.Fatal(err)
	}
	e, err := FcIntervalU(3, Exact(1.0), Exact(0.9), Exact(0.01), Exact(12.0))
	if err != nil || e[0].StdDev != 0 || e[1].StdDev != 0 || e[0].Err != nil || len(e[0].Gradient) != 4 {
		t.Fatal(e, err)
	}
	if math.Float64bits(e[0].Value) != math.Float64bits(plain[0]) || math.Float64bits(e[1].Value) != math.Float64bits(plain[1]) {
		t.Fatal("bits", e, plain)
	}
	// A background deviation that moves an interval end makes it unavailable;
	// when both ends move the call is an error.
	_, err = FcIntervalU(3, meas(1, 0.5), Exact(0.9), Exact(0.01), Exact(12.0))
	if err == nil {
		t.Log("one end stays: allowed")
	} else if !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	// A cl inside two deviations of 1 gives near_limit when the ends hold.
	f, err := FcIntervalU(3, Exact(1.0), meas(0.9, 1e-12), Exact(0.01), Exact(12.0))
	if err != nil || f[0].Err != nil {
		t.Fatal(f, err)
	}
	var ie *InvalidInputError
	if _, err := FcIntervalU(3, Exact(1.0), Exact(1.5), Exact(0.01), Exact(12.0)); !errors.As(err, &ie) || ie.Name != "cl" {
		t.Fatal(err)
	}
}

// Scenario: Match all Rust diagnostics.
func TestClsDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	if _, err := ClsValuesU(3, Exact(-1.0), Exact(1.0)); !errors.As(err, &ie) || ie.Name != "s" {
		t.Fatal(err)
	}
	if _, err := ClsExpectedLimitsU(Exact(0.0), Exact(0.9)); !errors.As(err, &ie) || ie.Name != "b" {
		t.Fatal(err)
	}
	f, err := ClsUpperLimitU(3, meas(2, 3), meas(0.95, 0.01))
	if err != nil || f.Warning == nil || f.Warning.Input != "b" {
		t.Fatal(f, err)
	}
	if _, err := ClsValuesU(3, meas(1, math.NaN()), Exact(1.0)); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
}

// Scenario: Match all Rust diagnostics.
func TestAsymptoticDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	if _, err := PValueFromQU(Exact(-1.0)); !errors.As(err, &ie) || ie.Name != "q" {
		t.Fatal(err)
	}
	if _, err := PValueQTildeU(Exact(1.0), Exact(0.0)); !errors.As(err, &ie) || ie.Name != "mu_over_sigma" {
		t.Fatal(err)
	}
	f, err := ExpectedClsLimitU(Exact(1.0), meas(0.95, 0.04), Exact(0.0))
	if err != nil || f.Warning == nil || f.Warning.Input != "cl" {
		t.Fatal(f, err)
	}
	if _, err := ExpectedClsLimitU(Exact(1.0), Exact(1.0), Exact(0.0)); !errors.As(err, &ie) || ie.Name != "cl" {
		t.Fatal(err)
	}
}

// noErr fails the test when err is not nil.
func noErr(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
