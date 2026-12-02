package fluidcompressible

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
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
	doc := string(must(os.ReadFile("../docs/go.md")))
	for rust, port := range rayleighPublicPorts() {
		qualified := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name := strings.Split(strings.TrimPrefix(qualified, "github.com/ricemath/ricemath-fluid-compressible-rust/go."), "[")[0]
		for _, identifier := range []string{rust, name} {
			if !strings.Contains(doc, fmt.Sprintf("`%s`", identifier)) {
				t.Errorf("docs/go.md: missing API name %s", identifier)
			}
		}
	}
}
