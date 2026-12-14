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
	"regexp"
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
	positions := token.NewFileSet()
	file := must(parser.ParseFile(positions, "example_test.go", source, parser.ParseComments))
	outputs := make([]string, 0, 2)
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := source[positions.Position(fn.Body.Pos()).Offset:positions.Position(fn.Body.End()).Offset]
		_, marked, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, _, ended := strings.Cut(marked, "// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(doc, block) {
			t.Errorf("docs/go.md: missing or changed Go block for %s", fn.Name.Name)
		}
		outputs = append(outputs, exampleOutput(t, fn.Name.Name, body))
	}
	if len(outputs) != 2 {
		t.Fatalf("marked examples: got %d, want 2", len(outputs))
	}
	return outputs
}

func exampleOutput(t *testing.T, name, body string) string {
	t.Helper()
	_, rest, ok := strings.Cut(body, "// Output:\n")
	if !ok {
		t.Fatalf("%s: missing Output block", name)
	}
	var lines []string
	for line := range strings.SplitSeq(rest, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "// ") {
			break
		}
		lines = append(lines, strings.TrimPrefix(line, "// "))
	}
	return strings.Join(lines, "\n")
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	for rust, port := range rayleighPublicPorts() {
		qualified := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name := strings.Split(strings.TrimPrefix(qualified, "ricemath.com/fluid-compressible."), "[")[0]
		for _, identifier := range []string{rust, name} {
			if !strings.Contains(doc, fmt.Sprintf("%#q", identifier)) {
				t.Errorf("docs/go.md: missing API name %s", identifier)
			}
		}
	}
}

func readmeFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readmeFile(t, "README.md")
	headings := []string{
		"# fluidcompressible, for Go\n", "**Languages:**", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-compressible.svg)](https://pkg.go.dev/ricemath.com/fluid-compressible)",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Number types\n",
		"\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n", "<!-- user-page -->",
	}
	pos := 0
	for _, h := range headings {
		i := strings.Index(readme[pos:], h)
		if i < 0 {
			t.Fatalf("README.md: missing or out of order: %q", strings.TrimSpace(h))
		}
		pos += i + len(h)
	}
}

func readmeProgramBody(goBlock string) string {
	var kept []string
	skip := false
	for line := range strings.SplitSeq(goBlock, "\n") {
		switch {
		case line == "package main", line == "func main() {", line == "}":
			continue
		case line == "import (":
			skip = true
			continue
		case skip:
			if line == ")" {
				skip = false
			}
			continue
		}
		kept = append(kept, line)
	}
	return strings.Trim(strings.Join(kept, "\n"), "\n")
}

func firstMarkedExample(t *testing.T, source string) (want, output string) {
	t.Helper()
	positions := token.NewFileSet()
	file := must(parser.ParseFile(positions, "example_test.go", source, parser.ParseComments))
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := source[positions.Position(fn.Body.Pos()).Offset:positions.Position(fn.Body.End()).Offset]
		_, marked, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, _, _ := strings.Cut(marked, "// docs:end")
		lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		want = strings.Join(lines, "\n")
		output = exampleOutput(t, fn.Name.Name, body)
		break
	}
	return want, output
}

func TestReadmeExampleMatchesFirstMarkedExample(t *testing.T) {
	readme := readmeFile(t, "README.md")
	source := readmeFile(t, "example_test.go")
	_, readme, _ = strings.Cut(readme, "\n## Quick start\n")
	_, goBlock, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	goBlock, _, _ = strings.Cut(goBlock, "\n```")
	got := readmeProgramBody(goBlock)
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

var (
	codeFence = regexp.MustCompile("(?s)```.*?```")
	codeSpan  = regexp.MustCompile("`[^`\n]*`")
)

func TestPackageDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := codeFence.ReplaceAllString(readmeFile(t, name), "")
		text = codeSpan.ReplaceAllString(text, "")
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
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") {
				t.Errorf("%s: link %q is neither relative nor https", name, target)
				continue
			}
			if strings.HasPrefix(target, "#") {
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
