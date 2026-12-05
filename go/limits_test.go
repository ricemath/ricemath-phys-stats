package physstats

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given both tables, when FC and classical limits run, then all reference rows and errors match.
func TestFcAcceptanceFcIntervalUpperLimitLowerLimitCentralIntervalReplay(t *testing.T) {
	limitsReplay[float64](t)
	limitsReplay[float32](t)
}

func limitsReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func(replayCase) ([]T, error)
	}{
		{"fc_acceptance", 23, 3, func(c replayCase) ([]T, error) {
			v, e := FcAcceptance(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
			return counts[T](v[:]), e
		}},
		{"fc_interval", 20, 4, func(c replayCase) ([]T, error) {
			v, e := FcInterval(c.count(0), arg[T](c, 1), arg[T](c, 2), arg[T](c, 3), arg[T](c, 4))
			return v[:], e
		}},
		{"upper_limit", 17, 5, func(c replayCase) ([]T, error) { v, e := UpperLimit(c.count(0), arg[T](c, 1)); return []T{v}, e }},
		{"lower_limit", 14, 3, func(c replayCase) ([]T, error) { v, e := LowerLimit(c.count(0), arg[T](c, 1)); return []T{v}, e }},
		{"central_interval", 16, 2, func(c replayCase) ([]T, error) { v, e := CentralInterval(c.count(0), arg[T](c, 1)); return v[:], e }},
	} {
		r, e := replay[T](tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		requireCondition(t, e == nil && r.rows == tc.rows && r.errorRows == tc.errors && r.xRows > 0, "%s: %+v %v", tc.name, r, e)
	}
}

// Given counts, when limits are computed, then their tail equations and ordering hold.
func TestUpperLimitLowerLimitCentralIntervalEquationsAndOrder(t *testing.T) {
	previous := 0.0
	for n := uint32(0); n < 40; n++ {
		up := checked[float64](t)(UpperLimit(n, 0.9))
		p := checked[float64](t)(PoissonCdf(n, up))
		wider := checked[float64](t)(UpperLimit(n, 0.95))
		interval := checked[[2]float64](t)(CentralInterval(n, 0.9))
		requireCondition(t, up > previous && up > float64(n) && wider > up && math.Abs(p-0.1) < 1e-14, "upper equation/order n=%d", n)
		requireCondition(t, interval[0] <= float64(n) && interval[1] > float64(n), "central n=%d", n)
		previous = up
		if n > 0 {
			lo := checked[float64](t)(LowerLimit(n, 0.9))
			q := checked[float64](t)(PoissonSf(n, lo))
			requireCondition(t, lo < float64(n) && math.Abs(q-0.1) < 1e-14, "lower n=%d", n)
		}
	}
}

// Given 95% one-sided and 90% central limits, when solved, then their endpoints agree.
func TestUpperLimitLowerLimitCentralIntervalSolveTheirEquations(t *testing.T) {
	for _, n := range []uint32{0, 1, 2, 5, 10, 100} {
		up := checked[float64](t)(UpperLimit(n, 0.95))
		p := checked[float64](t)(PoissonCdf(n, up))
		requireCondition(t, math.Abs(p-0.05) <= 1e-14, "upper n=%d", n)
		if n > 0 {
			lo := checked[float64](t)(LowerLimit(n, 0.95))
			q := checked[float64](t)(PoissonSf(n, lo))
			v := checked[[2]float64](t)(CentralInterval(n, 0.9))
			requireCondition(t, math.Abs(q-0.05) <= 1e-14 && math.Abs(v[0]-lo) <= 1e-12*lo && math.Abs(v[1]-up) <= 1e-12*up, "endpoints n=%d", n)
		}
	}
}

// Given zero counts, when limits run, then their logarithmic closed forms hold for both types.
func TestUpperLimitLowerLimitCentralIntervalZeroCountClosedForm(t *testing.T) {
	limitsZero[float64](t)
	limitsZero[float32](t)
}

func limitsZero[T Float](t *testing.T) {
	t.Helper()
	for _, cl := range []T{0.5, 0.9, 0.95, 0.99} {
		up := checked[T](t)(UpperLimit(0, cl))
		lo := checked[T](t)(LowerLimit(0, cl))
		v := checked[[2]T](t)(CentralInterval(0, cl))
		requireCondition(t, abs(up+ln(1-cl)) <= 4*epsilon[T]()*up && abs(v[1]+ln(T((1-cl)*0.5))) <= 4*epsilon[T]()*v[1], "closed forms cl=%g", cl)
		sameFloat(t, lo, T(0))
		sameFloat(t, v[0], T(0))
	}
}

// Given invalid inputs, when each classical limit runs, then the first input is named.
func TestUpperLimitLowerLimitCentralIntervalInputRules(t *testing.T) {
	for _, f := range []func(uint32, float32) error{
		func(n uint32, c float32) error { _, e := UpperLimit(n, c); return e },
		func(n uint32, c float32) error { _, e := LowerLimit(n, c); return e },
		func(n uint32, c float32) error { _, e := CentralInterval(n, c); return e },
	} {
		for _, tc := range []struct {
			n    uint32
			cl   float32
			name string
		}{
			{1_000_001, 0.9, "n"},
			{1_000_001, float32(math.NaN()), "n"},
			{3, 0, "cl"},
			{3, 1, "cl"},
			{3, float32(math.NaN()), "cl"},
			{3, float32(math.Inf(1)), "cl"},
		} {
			var input *InvalidInputError
			e := f(tc.n, tc.cl)
			requireCondition(t, errors.As(e, &input) && input.Name == tc.name, "input: %v", e)
		}
	}
}

// Given the Rust re-exports, when compared with callable Go ports, then both sets contain the same 30 functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"asimov_discovery_z": AsimovDiscoveryZ[float64], "asimov_discovery_z_unc": AsimovDiscoveryZUnc[float64], "asimov_exclusion_z": AsimovExclusionZ[float64],
		"normal_sf": NormalSf[float64], "normal_cdf": NormalCdf[float64], "z_from_p": ZFromP[float64],
		"poisson_pmf": PoissonPmf[float64], "poisson_cdf": PoissonCdf[float64], "poisson_sf": PoissonSf[float64],
		"upper_limit": UpperLimit[float64], "lower_limit": LowerLimit[float64], "central_interval": CentralInterval[float64],
		"discovery_p_value": DiscoveryPValue[float64], "lr_discovery_z": LrDiscoveryZ[float64], "discovery_count": DiscoveryCount[float64],
		"cls_values": ClsValues[float64], "cls_upper_limit": ClsUpperLimit[float64], "cls_expected_limits": ClsExpectedLimits[float64],
		"fc_acceptance": FcAcceptance[float64], "fc_interval": FcInterval[float64],
		"p_value_from_q": PValueFromQ[float64], "p_value_q_tilde": PValueQTilde[float64], "cls_from_q": ClsFromQ[float64], "expected_cls_limit": ExpectedClsLimit[float64],
		"li_ma_z": LiMaZ[float64], "onoff_profile_b": OnoffProfileB[float64], "onoff_q": OnoffQ[float64],
		"gross_vitells_p_global": GrossVitellsPGlobal[float64], "trials_factor": TrialsFactor[float64], "sidak_p_global": SidakPGlobal[float64],
	}
	data, e := os.ReadFile("../src/lib.rs")
	if e != nil {
		t.Fatal(e)
	}
	exports := regexp.MustCompile(`(?m)^pub use [^;]+;`).FindAllString(string(data), -1)
	names := regexp.MustCompile(`[A-Za-z_][A-Za-z_0-9]*`)
	found := map[string]bool{}
	for _, export := range exports {
		_, body, ok := strings.Cut(export, "::")
		if !ok {
			t.Fatalf("unsupported export: %s", export)
		}
		for _, name := range names.FindAllString(body, -1) {
			if name == "Error" || name == "Float" || name == "MAX_COUNT" || name == "MAX_MEAN" {
				continue
			}
			found[name] = true
			requireCondition(t, ports[name] != nil, "missing Go port: %s", name)
		}
	}
	requireCondition(t, len(found) == 30 && len(ports) == len(found), "Rust=%d Go=%d", len(found), len(ports))
	for name := range ports {
		requireCondition(t, found[name], "extra Go mapping: %s", name)
	}
}
