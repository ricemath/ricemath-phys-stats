package physstats

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-phys-stats-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-phys-stats-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "mu", Reason: "must be finite"}
	missing := &NoValueError{Reason: "underflow"}
	for _, tc := range []struct {
		err, sentinel, other error
		text                 string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input mu: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: underflow"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatalf("error contract: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"cases.tsv", 532}, {"cases_f32.tsv", 517}} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			columns := strings.Split("function\tcase\targs\tindex\terror\to\tscale\tk\tx", "\t")
			if !reflect.DeepEqual(table.Columns, columns) || len(table.Rows) != tc.rows {
				t.Fatalf("columns %v, rows %d", table.Columns, len(table.Rows))
			}
			for i, column := range columns {
				if table.Col(column) != i {
					t.Fatalf("column %s", column)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, input := range []string{"a\tb\nonly-one\n", "a\tb\none\ttwo\tthree\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(input), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", input)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("missing file: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) || math.Signbit(v) != strings.HasPrefix(field, "-") {
				t.Fatal("infinity")
			}
		case "bad":
			if err == nil {
				t.Fatal("invalid number accepted")
			}
		default:
			if !ok || err != nil || v != 1.25 {
				t.Fatal("finite number")
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
