package physstats

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-phys-stats-rust/go/internal/fixture"
)

// replayReport measures route O in units of eps*scale, with the row's bound k.
type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}

type replayCase struct {
	function, label  string
	args             []string
	index            int
	want             string
	oracle, scale, k float64
	x                float64
	hasX             bool
}

// arg returns NaN for a missing or malformed float; count returns MaxUint32
// for a missing or malformed count, matching tests/common/mod.rs.
func arg[T Float](c replayCase, i int) T {
	if i < 0 || i >= len(c.args) {
		return fromF64[T](math.NaN())
	}
	value, err := strconv.ParseFloat(c.args[i], 64)
	if err != nil {
		return fromF64[T](math.NaN())
	}
	return fromF64[T](value)
}

func (c replayCase) count(i int) uint32 {
	if i >= 0 && i < len(c.args) {
		n, err := strconv.ParseUint(c.args[i], 10, 32)
		if err == nil {
			return uint32(n)
		}
	}
	return math.MaxUint32
}

func counts[T Float](values []uint32) []T {
	out := make([]T, len(values))
	for i, n := range values {
		out[i] = T(n)
	}
	return out
}

func parseReplayCase(fields []string) (replayCase, error) {
	c := replayCase{function: fields[0], label: fields[1], want: fields[4]}
	if fields[2] != "-" {
		c.args = strings.Split(fields[2], ",")
	}
	index, err := strconv.Atoi(fields[3])
	if err != nil || index < 0 {
		return c, fmt.Errorf("bad index %q", fields[3])
	}
	c.index = index
	values := []*float64{&c.oracle, &c.scale, &c.k, &c.x}
	for i, value := range values {
		parsed, present, parseErr := fixture.Float(fields[5+i])
		if parseErr != nil {
			return c, fmt.Errorf("%s: %w", c.label, parseErr)
		}
		*value = parsed
		if !present {
			*value = math.NaN()
		}
		if i == 3 {
			c.hasX = present
		}
	}
	return c, nil
}

func cases[T Float]() (string, []replayCase, error) {
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return name, nil, fmt.Errorf("%s: %w", name, err)
	}
	if strings.Join(table.Columns, "\t") != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
		return name, nil, fmt.Errorf("%s: bad columns", name)
	}
	out := make([]replayCase, 0, len(table.Rows))
	for _, fields := range table.Rows {
		c, parseErr := parseReplayCase(fields)
		if parseErr != nil {
			return name, nil, fmt.Errorf("%s: %w", name, parseErr)
		}
		// Exercise each accessor on every row, as in the Rust helper.
		_ = arg[T](c, 0)
		_ = counts[T]([]uint32{c.count(0)})
		out = append(out, c)
	}
	return name, out, nil
}

func errorMatches(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var input *InvalidInputError
		return errors.As(got, &input) && input.Name == name
	}
	return want == "NoValue" && errors.Is(got, ErrNoValue)
}

// checkReplayValue keeps both fixture formulas unchanged, including exact zero
// scale and the independent route X allowance |x-o|.
func checkReplayValue[T Float](c replayCase, values []T, at string, report *replayReport) []string {
	if c.index >= len(values) {
		return []string{fmt.Sprintf("%s: no value %d", at, c.index)}
	}
	y := float64(values[c.index])
	unit := float64(epsilon[T]()) * c.scale
	bound := c.k * unit
	delta := math.Abs(y - c.oracle)
	if unit > 0 && delta/unit > report.worst {
		report.worst = delta / unit
	}
	var failures []string
	if math.IsNaN(delta) || delta > bound {
		failures = append(failures, fmt.Sprintf("%s: route O: got %e, oracle %e, error %e, bound %e", at, y, c.oracle, delta, bound))
	}
	if c.hasX {
		report.xRows++
		dx := math.Abs(y - c.x)
		if math.IsNaN(dx) || dx > bound+math.Abs(c.x-c.oracle) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %e, x %e", at, y, c.x))
		}
	}
	return failures
}

// replay computes a case once for its contiguous component rows and collects
// all failures. Errors match kind and input name. O: |y-o|<=k*eps*scale;
// X: |y-x|<=k*eps*scale+|x-o|. No rows is always an error.
func replay[T Float](function string, f func(replayCase) ([]T, error)) (replayReport, error) {
	name, all, err := cases[T]()
	report := replayReport{}
	if err != nil {
		return report, err
	}
	var failures []string
	var values []T
	var callErr error
	last, haveLast := "", false
	for _, c := range all {
		if c.function != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s %s index=%d", name, function, c.label, c.index)
		if !haveLast || last != c.label {
			values, callErr = f(c)
			last, haveLast = c.label, true
		}
		switch {
		case c.want != "-":
			report.errorRows++
			if !errorMatches(c.want, callErr) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, c.want, callErr))
			}
		case callErr != nil:
			failures = append(failures, fmt.Sprintf("%s: expected %e, got %v", at, c.oracle, callErr))
		default:
			failures = append(failures, checkReplayValue(c, values, at, &report)...)
		}
	}
	if report.rows == 0 {
		return report, fmt.Errorf("%s: no rows of %s", name, function)
	}
	if len(failures) > 0 {
		return report, fmt.Errorf("failed rows: %s: %d checks\n%s", name, len(failures), strings.Join(failures, "\n"))
	}
	return report, nil
}

func replay2[T Float](t *testing.T, name string, f func(T, T) (T, error)) replayReport {
	t.Helper()
	report, err := replay[T](name, func(c replayCase) ([]T, error) {
		value, callErr := f(arg[T](c, 0), arg[T](c, 1))
		return []T{value}, callErr
	})
	if err != nil {
		t.Errorf("%s", err)
	}
	return report
}

func replay3[T Float](t *testing.T, name string, f func(T, T, T) (T, error)) replayReport {
	t.Helper()
	report, err := replay[T](name, func(c replayCase) ([]T, error) {
		value, callErr := f(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
		return []T{value}, callErr
	})
	if err != nil {
		t.Errorf("%s", err)
	}
	return report
}

func TestReplayGuards(t *testing.T) {
	c := replayCase{args: []string{"bad", "1.5", "42"}}
	if !isNaN(arg[float64](c, 0)) || !isNaN(arg[float32](c, 3)) || c.count(0) != math.MaxUint32 || c.count(1) != math.MaxUint32 || c.count(2) != 42 || c.count(3) != math.MaxUint32 {
		t.Error("argument fallback")
	}
	if !errorMatches("InvalidInput:s", &InvalidInputError{Name: "s"}) || errorMatches("InvalidInput:b", &InvalidInputError{Name: "s"}) || errorMatches("NoValue", nil) {
		t.Error("error kind and input name")
	}
	_, err := replay[float64]("missing_function", func(replayCase) ([]float64, error) { t.Error("called missing function"); return nil, nil })
	if err == nil || !strings.Contains(err.Error(), "no rows") {
		t.Errorf("no rows: %v", err)
	}
	for _, values := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}, {1}} {
		report := replayReport{}
		failures := checkReplayValue(replayCase{oracle: 0, scale: 0, k: 16, x: 0, hasX: true}, values, "zero", &report)
		if len(failures) == 0 {
			t.Errorf("accepted %v at zero scale", values)
		}
	}
	report := replayReport{}
	if failures := checkReplayValue(replayCase{oracle: 0, scale: 0, k: 16}, []float64{0}, "exact", &report); len(failures) != 0 {
		t.Error(failures)
	}
	calls := 0
	report, err = replay[float64]("central_interval", func(c replayCase) ([]float64, error) {
		calls++
		if c.want != "-" {
			return nil, &InvalidInputError{Name: strings.TrimPrefix(c.want, "InvalidInput:")}
		}
		return nil, nil // Missing components must be collected across every value row.
	})
	if err == nil || !strings.HasPrefix(err.Error(), "failed rows") || calls >= report.rows {
		t.Errorf("component caching: calls=%d report=%+v err=%v", calls, report, err)
	}
}
