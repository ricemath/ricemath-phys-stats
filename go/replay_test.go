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

// worst is measured in eps*scale units; each row's bound is k.
type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}
type replayCase struct {
	fields              []string
	index               int
	oracle, scale, k, x float64
}

// Missing or malformed arguments give NaN (float) or MaxUint32 (count).
func arg[T Float](c replayCase, i int) T {
	args := strings.Split(c.fields[2], ",")
	if i >= 0 && i < len(args) {
		if v, err := strconv.ParseFloat(args[i], 64); err == nil {
			return fromF64[T](v)
		}
	}
	return fromF64[T](math.NaN())
}

func (c replayCase) count(i int) uint32 {
	args := strings.Split(c.fields[2], ",")
	if i >= 0 && i < len(args) {
		if v, err := strconv.ParseUint(args[i], 10, 32); err == nil {
			return uint32(v)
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

func cases[T Float]() (string, []replayCase, error) {
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return name, nil, err
	}
	if strings.Join(table.Columns, "\t") != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
		return name, nil, fmt.Errorf("%s: bad columns", name)
	}
	out := make([]replayCase, 0, len(table.Rows))
	for _, fields := range table.Rows {
		index, parseErr := strconv.Atoi(fields[3])
		if parseErr != nil || index < 0 {
			return name, nil, fmt.Errorf("%s: bad index %q", name, fields[3])
		}
		c := replayCase{fields: fields, index: index}
		for i, dst := range []*float64{&c.oracle, &c.scale, &c.k, &c.x} {
			v, present, numberErr := fixture.Float(fields[5+i])
			if numberErr != nil {
				return name, nil, fmt.Errorf("%s: %w", name, numberErr)
			}
			*dst = v
			if !present {
				*dst = math.NaN()
			}
		}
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

// O: |y-o|<=k*eps*scale (exact at zero scale).
// X: |y-x|<=k*eps*scale+|x-o|. All failures are collected.
func checkReplayValue[T Float](c replayCase, values []T, report *replayReport) string {
	if c.index >= len(values) {
		return fmt.Sprintf("missing component %d", c.index)
	}
	y := float64(values[c.index])
	unit := float64(epsilon[T]()) * c.scale
	bound, delta := c.k*unit, math.Abs(y-c.oracle)
	if unit > 0 {
		report.worst = math.Max(report.worst, delta/unit)
	}
	failure := ""
	if math.IsNaN(delta) || delta > bound {
		failure = fmt.Sprintf("route O: got %e oracle %e bound %e; ", y, c.oracle, bound)
	}
	if c.fields[8] != "-" {
		report.xRows++
		dx := math.Abs(y - c.x)
		if math.IsNaN(dx) || dx > bound+math.Abs(c.x-c.oracle) {
			failure += fmt.Sprintf("route X: got %e x %e", y, c.x)
		}
	}
	return failure
}

// replay calls f once per contiguous case, checks error kind/input name, and
// returns all failed checks together. A function without rows always fails.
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
		if c.fields[0] != function {
			continue
		}
		report.rows++
		if !haveLast || last != c.fields[1] {
			values, callErr = f(c)
			last, haveLast = c.fields[1], true
		}
		failure := ""
		switch {
		case c.fields[4] != "-":
			report.errorRows++
			if !errorMatches(c.fields[4], callErr) {
				failure = fmt.Sprintf("expected %s got %v", c.fields[4], callErr)
			}
		case callErr != nil:
			failure = fmt.Sprintf("unexpected error %v", callErr)
		default:
			failure = checkReplayValue(c, values, &report)
		}
		if failure != "" {
			failures = append(failures, fmt.Sprintf("%s index=%d: %s", c.fields[1], c.index, failure))
		}
	}
	if report.rows == 0 {
		return report, fmt.Errorf("%s: no rows of %s", name, function)
	}
	if len(failures) > 0 {
		return report, fmt.Errorf("failed rows: %s %s\n%s", name, function, strings.Join(failures, "\n"))
	}
	return report, nil
}

func replayScalar[T Float](t *testing.T, name string, f any) replayReport {
	t.Helper()
	report, err := replay[T](name, func(c replayCase) ([]T, error) {
		var v T
		var callErr error
		switch fn := f.(type) {
		case func(T, T) (T, error):
			v, callErr = fn(arg[T](c, 0), arg[T](c, 1))
		case func(T, T, T) (T, error):
			v, callErr = fn(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
		default:
			t.Fatal("unsupported argument shape")
		}
		return []T{v}, callErr
	})
	if err != nil {
		t.Errorf("%s", err)
	}
	return report
}
