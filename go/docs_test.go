package fluidcompressible

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	outputs := documentedExamples(t, doc, source)
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	actual, _, closed := strings.Cut(rest, "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	want := strings.Join(outputs, "\n")
	if actual != want {
		docLine := strings.Count(doc[:len(doc)-len(rest)], "\n") + 1
		gotLines, wantLines := strings.Split(actual, "\n"), strings.Split(want, "\n")
		for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
			got, expected := "<missing>", "<missing>"
			if i < len(gotLines) {
				got = gotLines[i]
			}
			if i < len(wantLines) {
				expected = wantLines[i]
			}
			if got != expected {
				t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", docLine+i, i+1, got, expected)
			}
		}
	}
}

func documentedExamples(t *testing.T, doc, source string) []string {
	t.Helper()
	want, output := firstMarkedExample(t, source)
	// The program body is inside func main, so it has one more tab in README.md.
	var trimmed []string
	for line := range strings.SplitSeq(got, "\n") {
		trimmed = append(trimmed, strings.TrimPrefix(line, "\t"))
	}
	got = strings.Join(trimmed, "\n")
	if got != want {
		t.Errorf("README.md: go block differs from example_test.go\ngot:\n%s\nwant:\n%s", got, want)
	}
	_, text, ok := strings.Cut(readme, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	text, _, _ = strings.Cut(text, "\n```")
	gotLines, wantLines := strings.Split(text, "\n"), strings.Split(output, "\n")
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(gotLines) {
			g = gotLines[i]
		}
		if i < len(wantLines) {
			w = wantLines[i]
		}
		if g != w {
			t.Errorf("README.md: output line %d: got %q, want %q", i+1, g, w)
		}
	}
}

func TestPackageDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := readmeFile(t, name)
		for rest := text; ; {
			_, after, ok := strings.Cut(rest, "](")
			if !ok {
				break
			}
			target, tail, _ := strings.Cut(after, ")")
			rest = tail
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "#") {
				t.Errorf("%s: link %q is neither relative nor https", name, target)
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := readmeFile(t, "CHANGELOG.md")
	_, rest, ok := strings.Cut(log, "\n## [")
	if !ok {
		t.Fatal("CHANGELOG.md: no version entry")
	}
	version, _, _ := strings.Cut(rest, "]")
	if version != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", version, Version)
	}
	if !strings.Contains(log, "`go/v"+Version+"`") && !strings.Contains(log, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	module := "ricemath.com/fluid-compressible"
	oldPath := "github.com/ricemath/" + "ricemath-fluid-compressible-rust/go"
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() || path == "docs_test.go" || strings.HasPrefix(path, "testdata") {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		text := string(data)
		if strings.Contains(text, oldPath) {
			t.Errorf("%s: names %s", path, oldPath)
		}
		for line := range strings.SplitSeq(text, "\n") {
			if strings.HasPrefix(strings.TrimSpace(line), "replace ") && strings.Contains(line, module) {
				t.Errorf("%s: replace line %q", path, line)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
