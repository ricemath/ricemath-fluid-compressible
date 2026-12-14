package fluidcompressible

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

type pageBlock struct{ lang, text string }

// pageBlocks returns the fenced blocks of go/README.md in order, without the list indent.
func pageBlocks(t *testing.T) []pageBlock {
	t.Helper()
	var blocks []pageBlock
	var cur []string
	lang, indent, open := "", "", false
	for line := range strings.SplitSeq(readmeFile(t, "README.md"), "\n") {
		trimmed := strings.TrimLeft(line, " ")
		switch {
		case !open && strings.HasPrefix(trimmed, "```"):
			lang, indent, open, cur = strings.TrimPrefix(trimmed, "```"), line[:len(line)-len(trimmed)], true, nil
		case open && trimmed == "```":
			blocks = append(blocks, pageBlock{lang, strings.Join(cur, "\n")})
			open = false
		case open:
			cur = append(cur, strings.TrimPrefix(line, indent))
		}
	}
	return blocks
}

func goToolPath() string {
	path := filepath.Join(runtime.GOROOT(), "bin", "go")
	if _, err := os.Stat(path); err == nil {
		return path
	}
	return "go"
}

func runPageProgram(t *testing.T, source string) string {
	t.Helper()
	module := must(os.Getwd())
	dir := t.TempDir()
	goMod := "module pageexamples\n\ngo 1.24\n\nrequire ricemath.com/fluid-compressible v0.0.0\n\n" +
		"replace ricemath.com/fluid-compressible => " + module + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(goMod), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(goToolPath(), "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimRight(string(out), "\n")
}

// TestPageExamplesPrintTheShownResult runs every Go example of go/README.md and compares the
// printed lines with the text block under it.
func TestPageExamplesPrintTheShownResult(t *testing.T) {
	blocks := pageBlocks(t)
	var programs []pageBlock // complete programs with their shown output
	var snippets []pageBlock // function examples with their shown output
	for i := 0; i+1 < len(blocks); i++ {
		if blocks[i].lang != "go" || blocks[i+1].lang != "text" {
			continue
		}
		if strings.HasPrefix(blocks[i].text, "package main") {
			programs = append(programs, pageBlock{blocks[i].text, blocks[i+1].text})
		} else {
			snippets = append(snippets, pageBlock{blocks[i].text, blocks[i+1].text})
		}
	}
	if len(programs) != 2 {
		t.Fatalf("README.md: %d complete programs, want 2 (a result and an error)", len(programs))
	}
	if len(snippets) != 50 {
		t.Fatalf("README.md: %d function examples, want 50", len(snippets))
	}
	for i, p := range programs {
		if got := runPageProgram(t, p.lang); got != p.text {
			t.Errorf("README.md: program %d printed:\n%s\nthe page shows:\n%s", i+1, got, p.text)
		}
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tfluidcompressible \"ricemath.com/fluid-compressible\"\n)\n\n")
	for i, s := range snippets {
		fmt.Fprintf(&src, "func example%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(s.lang, "\n", "\n\t"))
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&src, "\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	src.WriteString("}\n")
	out := runPageProgram(t, src.String())
	for i, s := range snippets {
		_, rest, _ := strings.Cut(out, fmt.Sprintf("=== %d\n", i))
		got, _, _ := strings.Cut(rest, "\n=== ")
		if strings.TrimRight(got, "\n") != s.text {
			t.Errorf("README.md: function example %d printed %q, the page shows %q", i+1, got, s.text)
		}
	}
}
