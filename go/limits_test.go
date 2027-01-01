package physstats

import (
	"io/fs"
	"math"
	"os"
	"path/filepath"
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
		requireCondition(t, e == nil && r.rows == tc.rows && r.errorRows == tc.errors && (tc.name == "fc_acceptance" || r.xRows > 0), "%s: %+v %v", tc.name, r, e)
	}
}

// Given counts, when limits are solved, then tail equations, ordering and central endpoints agree.
func TestUpperLimitLowerLimitCentralIntervalEquationsAndOrder(t *testing.T) {
	previous := 0.0
	for n := uint32(0); n <= 100; n++ {
		up := checked[float64](t)(UpperLimit(n, 0.9))
		wider := checked[float64](t)(UpperLimit(n, 0.95))
		v := checked[[2]float64](t)(CentralInterval(n, 0.9))
		requireCondition(t, up > previous && up > float64(n) && wider > up && v[0] <= float64(n) && v[1] > float64(n), "order n=%d", n)
		previous = up
		for _, cl := range []float64{0.9, 0.95} {
			u := checked[float64](t)(UpperLimit(n, cl))
			p := checked[float64](t)(PoissonCdf(n, u))
			requireCondition(t, math.Abs(p-(1-cl)) < 1e-14, "upper equation n=%d cl=%g", n, cl)
			if n > 0 {
				lo := checked[float64](t)(LowerLimit(n, cl))
				q := checked[float64](t)(PoissonSf(n, lo))
				requireCondition(t, lo < float64(n) && math.Abs(q-(1-cl)) < 1e-14, "lower equation n=%d cl=%g", n, cl)
				if cl > 0.9 {
					requireCondition(t, math.Abs(v[0]-lo) <= 1e-12*lo && math.Abs(v[1]-u) <= 1e-12*u, "central endpoints n=%d", n)
				}
			}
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
		for _, n := range []uint32{3, 1_000_001} {
			for _, cl := range []float32{0, 1, float32(math.NaN()), float32(math.Inf(1))} {
				name := "cl"
				if n > 1_000_000 {
					name = "n"
				}
				requireCondition(t, errorMatches("InvalidInput:"+name, f(n, cl)), "n=%d cl=%g", n, cl)
			}
		}
		requireCondition(t, errorMatches("InvalidInput:n", f(1_000_001, 0.9)), "invalid count")
	}
}

func goGeneratedOmissions(t *testing.T, generated map[string]bool, ports map[string]any) map[string]bool {
	t.Helper()
	// Each omitted uncertainty form must have a documented reason and a Go plain function.
	page := string(repoFile(t, "go/README.md"))
	heading := "## Forms with uncertainty that are not in this language yet\n"
	_, section, ok := strings.Cut(page, heading)
	requireCondition(t, ok, "missing uncertainty omission table")
	section, _, _ = strings.Cut(section, "\n## ")
	omitted := map[string]bool{}
	goSrc := goSourceForCoverage(t)
	for _, row := range regexp.MustCompile("(?m)^\\| `([a-z_0-9]+)` \\| ([^|]+) \\|$").FindAllStringSubmatch(section, -1) {
		name, reason := row[1], strings.TrimSpace(row[2])
		plain := strings.TrimSuffix(strings.TrimSuffix(name, "_propagate"), "_u")
		requireCondition(t, plain != name && ports[plain] != nil, "omission has no Go plain function: %s", name)
		requireCondition(t, generated[name] && ports[name] == nil, "omission is not an unported generated form: %s", name)
		requireCondition(t, reason != "" && !omitted[name], "empty reason or duplicate omission: %s", name)
		for _, opening := range []string{"[", "("} {
			requireCondition(t, !strings.Contains(goSrc, "func "+camel(name)+opening), "omission already has a Go form: %s", name)
		}
		omitted[name] = true
	}
	return omitted
}

// Given the Rust re-exports, when compared with Go ports, then the 30 scalar functions match.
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
		"beta_cdf": BetaCdf[float64], "beta_quantile": BetaQuantile[float64], "cash": Cash[float64], "cstat": Cstat[float64],
		"cstat_expected": CstatExpected[float64], "wstat": Wstat[float64], "fraction_interval_bayes": FractionIntervalBayes[float64],
		"count_ratio_interval": CountRatioInterval[float64], "hardness_ratio_interval": HardnessRatioInterval[float64],
		"fraction_interval_exact": FractionIntervalExact[float64], "fraction_interval_wilson": FractionIntervalWilson[float64],
		"fraction_median_bayes": FractionMedianBayes[float64],

		"onoff_p_bi": OnoffPBi[float64], "onoff_z_bi": OnoffZBi[float64], "fc_gauss_acceptance": FcGaussAcceptance[float64],
		"fc_gauss_interval": FcGaussInterval[float64], "fc_gauss_interval_sigma": FcGaussIntervalSigma[float64],
	}
	// Check repository availability before validating generated-form omissions.
	data := repoFile(t, "src/lib.rs")
	// Generated forms follow their plain functions in documentation and language bindings.
	generated := map[string]bool{}
	dir := os.DirFS(filepath.Join(repoRoot(t), "src/generated"))
	files, err := fs.Glob(dir, "*.rs")
	requireCondition(t, err == nil, "generated sources: %v", err)
	for _, name := range files {
		data, err := fs.ReadFile(dir, name)
		requireCondition(t, err == nil, "generated source: %v", err)
		for _, match := range regexp.MustCompile(`(?m)^pub fn (\w+)[(<]`).FindAllStringSubmatch(string(data), -1) {
			generated[match[1]] = true
		}
	}
	omitted := goGeneratedOmissions(t, generated, ports)
	exports := regexp.MustCompile(`(?m)^pub use [^:;]+::([^;]+);`).FindAllStringSubmatch(string(data), -1)
	names := regexp.MustCompile(`\b[a-z_][a-z_0-9]*\b`)
	found := map[string]bool{}
	for _, export := range exports {
		// Public function identifiers are lowercase; types and constants are excluded.
		for _, name := range names.FindAllString(export[1], -1) {
			if generated[name] {
				if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
					requireCondition(t, omitted[name], "missing Go uncertainty form or documented reason: %s", name)
				}
				continue
			}
			found[name] = true
			// The batch API and kernel name are available only in Rust.
			if name == "onoff_profile_b_batch" || name == "batch_kernel" {
				continue
			}
			requireCondition(t, ports[name] != nil, "missing Go port: %s", name)
		}
	}
	requireCondition(t, len(found) == 49 && len(ports)+2 == len(found), "Rust=%d Go=%d", len(found), len(ports))
}
