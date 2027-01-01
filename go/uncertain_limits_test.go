package physstats

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func camel(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

func goSourceForCoverage(t *testing.T) string {
	t.Helper()
	var goSrc strings.Builder
	goFiles, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range goFiles {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, err := os.ReadFile(filepath.Clean(f))
		if err != nil {
			t.Fatal(err)
		}
		goSrc.Write(b)
	}
	return goSrc.String()
}

func goUncertaintyExceptions(t *testing.T, goSrc string) map[string]bool {
	t.Helper()
	page, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	exceptions := map[string]bool{}
	for _, row := range strings.Split(string(page), "\n") {
		cells := strings.Split(row, "|")
		if len(cells) != 4 {
			continue
		}
		name := strings.Trim(strings.TrimSpace(cells[1]), "`")
		base := strings.TrimSuffix(name, "_u")
		if base == name || strings.TrimSpace(cells[2]) == "" {
			continue
		}
		if !strings.Contains(goSrc, "func "+camel(base)+"[") {
			t.Errorf("exception %s has no plain Go function", name)
		}
		if strings.Contains(goSrc, "func "+camel(base)+"U[") {
			t.Errorf("exception %s already has a Go form", name)
		}
		exceptions[base] = true
	}
	return exceptions
}

// Scenario: Every function with an uncertain form in src/ has one in Go.
func TestEveryRustUncertainFormHasGoForm(t *testing.T) {
	files, err := filepath.Glob("../src/*.rs")
	if err != nil || len(files) == 0 {
		t.Skip("the module is used alone: no Rust sources next to it")
	}
	rustRe := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)_u<`)
	goSrc := goSourceForCoverage(t)
	exceptions := goUncertaintyExceptions(t, goSrc)
	seen := 0
	for _, f := range files {
		b, err := os.ReadFile(filepath.Clean(f))
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range rustRe.FindAllStringSubmatch(string(b), -1) {
			seen++
			for _, name := range []string{camel(m[1]) + "U", camel(m[1]) + "Propagate"} {
				if !strings.Contains(goSrc, "func "+name+"[") && !exceptions[m[1]] {
					t.Errorf("%s has an uncertain form in Rust but Go has no %s", m[1], name)
				}
			}
		}
	}
	if seen < 28 {
		t.Fatalf("found only %d uncertain forms in src/", seen)
	}
}

// slope is a central finite difference of a plain function, independent of
// the analytic gradient.
func slope(f func(float64) (float64, error), x, h float64) float64 {
	a, errA := f(x + h)
	b, errB := f(x - h)
	if errA != nil || errB != nil {
		return math.NaN()
	}
	return (a - b) / (2 * h)
}

type limCase struct {
	name  string
	plain func(float64) (float64, error)
	u     func(Measured[float64]) (Field[float64], error)
	x, s  float64
}

// Scenario: The new forms keep the plain bits and give the finite-difference slope.
func TestLimitsPoissonZUnderPlain(t *testing.T) {
	cases := []limCase{}
	for _, n := range []uint32{0, 1, 3, 12} {
		n := n
		cases = append(cases,
			limCase{
				"pmf", func(x float64) (float64, error) { return PoissonPmf(n, x) },
				func(m Measured[float64]) (Field[float64], error) { return PoissonPmfU(n, m) }, 4.5, 0.2,
			},
			limCase{
				"cdf", func(x float64) (float64, error) { return PoissonCdf(n, x) },
				func(m Measured[float64]) (Field[float64], error) { return PoissonCdfU(n, m) }, 4.5, 0.2,
			},
			limCase{
				"sf", func(x float64) (float64, error) { return PoissonSf(n, x) },
				func(m Measured[float64]) (Field[float64], error) { return PoissonSfU(n, m) }, 4.5, 0.2,
			},
			limCase{
				"upper", func(x float64) (float64, error) { return UpperLimit(n, x) },
				func(m Measured[float64]) (Field[float64], error) { return UpperLimitU(n, m) }, 0.9, 0.01,
			},
		)
		if n > 0 {
			cases = append(cases, limCase{
				"lower", func(x float64) (float64, error) { return LowerLimit(n, x) },
				func(m Measured[float64]) (Field[float64], error) { return LowerLimitU(n, m) }, 0.9, 0.01,
			})
		}
	}
	cases = append(cases, limCase{"zfromp", ZFromP[float64], ZFromPU[float64], 0.01, 0.001})
	for _, c := range cases {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		f, err := c.u(meas(c.x, c.s))
		if err != nil || f.Err != nil {
			t.Fatal(c.name, err, f.Err)
		}
		if math.Float64bits(f.Value) != math.Float64bits(want) {
			t.Errorf("%s: bits differ", c.name)
		}
		g := slope(c.plain, c.x, 1e-6*c.x)
		if math.Abs(f.Gradient[0]-g) > 1e-4*math.Abs(g)+1e-12 {
			t.Errorf("%s: gradient %v, finite difference %v", c.name, f.Gradient[0], g)
		}
		if math.Abs(float64(f.StdDev)-math.Abs(g)*c.s) > 1e-4*math.Abs(g)*c.s+1e-12 {
			t.Errorf("%s: std_dev %v", c.name, f.StdDev)
		}
		e, err := c.u(meas(c.x, 0))
		if err != nil || e.StdDev != 0 {
			t.Errorf("%s: exact input gives %v %v", c.name, e.StdDev, err)
		}
	}
}

// Scenario: Bad inputs, near_limit and the central interval.
func TestLimitsDiagnostics(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := PoissonSfU(3, meas(2.0, bad))
		var ue *UncertainError
		if !errors.As(err, &ue) || !strings.Contains(err.Error(), "std_dev") {
			t.Errorf("bad std_dev %v: %v", bad, err)
		}
	}
	if _, err := UpperLimitU(3, meas(1.5, 0.1)); err == nil {
		t.Error("cl outside (0,1) must be an error")
	}
	if _, err := ZFromPU(meas(1.5, 0.1)); err == nil {
		t.Error("p outside range must be an error")
	}
	f, err := UpperLimitU(3, meas(0.99, 0.01))
	if err != nil || f.Warning == nil || f.Warning.Input != "cl" {
		t.Errorf("want near_limit for cl: %v %v", f.Warning, err)
	}
	f, err = PoissonCdfU(3, meas(0.5, 0.4))
	if err != nil || f.Warning == nil || f.Warning.Input != "mu" {
		t.Errorf("want near_limit for mu: %v %v", f.Warning, err)
	}
}

// Scenario: The central interval gives both ends.
func TestCentralIntervalU(t *testing.T) {
	iv, err := CentralIntervalU(3, meas(0.9, 0.01))
	plain, perr := CentralInterval(3, 0.9)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || math.Float64bits(iv[0].Value) != math.Float64bits(plain[0]) ||
		math.Float64bits(iv[1].Value) != math.Float64bits(plain[1]) ||
		iv[0].Gradient[0] >= 0 || iv[1].Gradient[0] <= 0 || iv[0].StdDev <= 0 {
		t.Errorf("central interval: %v %v", iv, err)
	}
	iv0, err := CentralIntervalU(0, meas(0.9, 0.01))
	if err != nil || iv0[0].Gradient[0] != 0 || iv0[1].StdDev <= 0 {
		t.Errorf("central interval n=0: %v %v", iv0, err)
	}
	if _, err := PoissonSfPropagate(3, []float64{2, 3}, []float64{0, 0}, nil); !errors.Is(err, ErrUnavailable) {
		t.Errorf("shape error: %v", err)
	}
}
