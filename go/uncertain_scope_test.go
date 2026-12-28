package fluidcompressible

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// TestUncertaintyScopeComplete checks that every in-scope function of docs/uncertainty-scope.md
// has a U form and a Propagate form in the Go sources.
func TestUncertaintyScopeComplete(t *testing.T) {
	doc, err := os.ReadFile("../docs/uncertainty-scope.md")
	if err != nil {
		t.Skip("scope document not available:", err)
	}
	files, err := filepath.Glob("uncertain*.go")
	if err != nil {
		t.Fatal(err)
	}
	var src strings.Builder
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, err := os.ReadFile(filepath.Clean(f))
		if err != nil {
			t.Fatal(err)
		}
		src.Write(b)
	}
	text := src.String()
	re := regexp.MustCompile("(?m)^\\| `([a-z_0-9]+)` \\| In scope")
	n := 0
	for _, m := range re.FindAllStringSubmatch(string(doc), -1) {
		n++
		var name strings.Builder
		for _, p := range strings.Split(m[1], "_") {
			name.WriteString(strings.ToUpper(p[:1]) + p[1:])
		}
		for _, suffix := range []string{"U[", "Propagate["} {
			if !strings.Contains(text, "func "+name.String()+suffix) {
				t.Errorf("%s: no func %s%s", m[1], name.String(), suffix)
			}
		}
	}
	if n < 61 {
		t.Errorf("only %d in-scope rows found", n)
	}
}
