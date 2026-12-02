package fluidcompressible

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-compressible-rust/go/internal/fixture"
)

type report struct {
	rows, errorRows, xRows, monoSteps int
	worst                             float64
}

func num(s string) float64 { return must(strconv.ParseFloat(s, 64)) }

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

func closeEnough[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func branch(s, first, second string) int {
	if s == first {
		return 0
	}
	if s == second {
		return 1
	}
	panic("invalid branch: " + s)
}
func regime(s string) Regime           { return Regime(branch(s, "subsonic", "supersonic")) }
func shockBranch(s string) ShockBranch { return ShockBranch(branch(s, "weak", "strong")) }

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 3)
	for _, c := range []string{"gamma", "a1", "a2"} {
		if v, ok := opt(row[table.Col(c)]); ok {
			a = append(a, fromF64[T](v))
		}
	}
	return a
}

func failureMessage(file string, failures []string) string {
	return fmt.Sprintf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
}

func finish(t *testing.T, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("%s", failureMessage(file, failures))
	}
}

// replay accepts every numeric argument shape; adapters below accept typed function values.
// O: |y-o|<=k*eps*scale; X adds |x-o|; P allows 2*max(adjacent bounds).
func replay[T Float](t *testing.T, name string, f func(string, []T) (T, error)) report {
	t.Helper()
	r, failures := replayRows(name, f)
	finish(t, name, failures)
	t.Logf("%s: %+v", name, r)
	return r
}

func replayRows[T Float](name string, f func(string, []T) (T, error)) (report, []string) {
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		panic(err)
	}
	var r report
	var failures failureSet
	last := make(map[string][2]float64)
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		if get("function") != name {
			continue
		}
		r.rows++
		at := fmt.Sprintf("%s %s gamma=%s branch=%s a1=%s a2=%s", file, name, get("gamma"), get("branch"), get("a1"), get("a2"))
		v, e := f(get("branch"), args[T](table, row))
		if want := get("error"); want != "-" {
			r.errorRows++
			failures.check(matchesError(e, want), fmt.Sprintf("%s: expected %s, got %v", at, want, e))
			continue
		}
		o := num(get("o"))
		if e != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %g, got %v", at, o, e))
			continue
		}
		y := float64(v)
		unit := eps[T]() * num(get("scale"))
		bound := num(get("k")) * unit
		if unit > 0 {
			r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
		}
		failures.check(within(math.Abs(y-o), bound), fmt.Sprintf("%s: route O: got %g oracle %g bound %g", at, y, o, bound))
		if x, ok := opt(get("x")); ok {
			r.xRows++
			failures.check(within(math.Abs(y-x), bound+math.Abs(x-o)), at+": route X")
		}
		failures = append(failures, monotonic(&r, last, get("gamma"), get("mono"), at, y, bound)...)

	}
	failures.check(r.rows > 0, "no rows of "+name)
	return r, failures
}

func matchesError(e error, want string) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(e, &invalid) && invalid.Name == name
	}
	return errors.Is(e, ErrNoValue)
}

func replay1[T Float](t *testing.T, n string, f func(T) (T, error)) report {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0]) })
}

func replay2[T Float](t *testing.T, n string, f func(T, T) (T, error)) report {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0], a[1]) })
}

func replay3[T Float](t *testing.T, n string, f func(T, T, T) (T, error)) report {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

func replayRegime[T Float](t *testing.T, n string, f func(T, T, Regime) (T, error)) report {
	return replay(t, n, func(b string, a []T) (T, error) { return f(a[0], a[1], regime(b)) })
}

func replayShock[T Float](t *testing.T, n string, f func(T, T, T, ShockBranch) (T, error)) report {
	return replay(t, n, func(b string, a []T) (T, error) { return f(a[0], a[1], a[2], shockBranch(b)) })
}

func monotonic(r *report, last map[string][2]float64, g, d, at string, y, bound float64) []string {
	if d == "-" {
		return nil
	}
	prev, ok := last[g]
	last[g] = [2]float64{y, bound}
	if !ok {
		return nil
	}
	r.monoSteps++
	step := y - prev[0]
	if d != "up" {
		step = -step
	}
	if !within(-step, 2*math.Max(bound, prev[1])) {
		return []string{at + ": route P: not " + d}
	}
	return nil
}

type failureSet []string

func (f *failureSet) check(ok bool, message string) {
	if !ok {
		*f = append(*f, message)
	}
}

// Compile-check the reusable replay signatures before their function rows arrive.
var (
	_ = replay1[float64]
	_ = replay3[float64]
	_ = replayRegime[float64]
	_ = replayShock[float64]
)
