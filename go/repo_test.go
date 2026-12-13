package fluidcompressible

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

// repoMissing reports a path that is not in the repository: a fault when
// RICEMATH_REPO_TESTS is 1, else a skip.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// Given a fixture copy in testdata, when the repository folder is present, then each copy equals its source.
func TestFixtureCopiesMatchTheRepository(t *testing.T) {
	source := repoDir(t, "tests/fixtures")
	entries, err := os.ReadDir("testdata/fixtures")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		want, err := fs.ReadFile(source, entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		got, err := os.ReadFile(filepath.Join("testdata", "fixtures", entry.Name()))
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(got, want) {
			t.Fatalf("testdata/fixtures/%s differs from tests/fixtures/%s", entry.Name(), entry.Name())
		}
	}
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}
