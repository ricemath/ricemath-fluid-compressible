package fluidcompressible

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-compressible-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-fluid-compressible-rust/go\n\ngo 1.24\n" {
		t.Fatal("module must use Go 1.24 and the standard library only")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("go.sum must not exist")
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "gamma", Reason: "must be finite and greater than 1"}
	noValue := &NoValueError{Reason: "outside range"}
	noConvergence := &NoConvergenceError{Reason: "iteration limit"}
	cases := []struct {
		err, sentinel error
		text          string
	}{
		{invalid, ErrInvalidInput, "invalid input gamma: must be finite and greater than 1"},
		{noValue, ErrNoValue, "no value: outside range"},
		{noConvergence, ErrNoConvergence, "no convergence: iteration limit"},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Fatalf("got %q, want %q", tc.err, tc.text)
		}
		for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence, errors.New("other")} {
			if errors.Is(wrapped, sentinel) != errors.Is(sentinel, tc.sentinel) {
				t.Fatalf("wrong error kind: %v", wrapped)
			}
		}
	}
	var gotInvalid *InvalidInputError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotValue) || *gotValue != *noValue {
		t.Fatal("no value fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", noConvergence), &gotConvergence) || *gotConvergence != *noConvergence {
		t.Fatal("no convergence fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"values.tsv": 6653, "values_f32.tsv": 6609} {
		path := "../tests/fixtures/" + name
		table, err := fixture.Read(path)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count {
			t.Fatalf("%s: got %d rows", name, len(table.Rows))
		}
		//nolint:gosec // The path is selected from the two repository fixtures above.
		data, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		for _, line := range strings.Split(string(data), "\n") {
			if strings.HasPrefix(line, "#") {
				continue
			}
			if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
				t.Fatal("header differs")
			}
			break
		}
		for i, column := range table.Columns {
			if table.Col(column) != i {
				t.Fatalf("missing column %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("unknown column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	for _, text := range []string{"a\tb\n1\n", "a\n1\t2\n", "# no header\n", ""} {
		path := filepath.Join(t.TempDir(), "malformed.tsv")
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent.tsv")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"0", "-2.5", "1e-20", "nan", "inf", "-inf"} {
		value, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("%s: %v", field, err)
		}
		switch field {
		case "nan":
			if !math.IsNaN(value) {
				t.Fatal("expected NaN")
			}
		case "inf":
			if !math.IsInf(value, 1) {
				t.Fatal("expected positive infinity")
			}
		case "-inf":
			if !math.IsInf(value, -1) {
				t.Fatal("expected negative infinity")
			}
		case "-2.5":
			if value != -2.5 {
				t.Fatal("wrong finite value")
			}
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing value rejected")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("bad number accepted")
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1;-2;3", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, -2, 3}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list rejected")
	}
	for _, field := range []string{"1,bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("bad list accepted: %s", field)
		}
	}
}
