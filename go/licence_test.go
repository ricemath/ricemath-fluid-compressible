package fluidcompressible

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// Given the module folder, when it is read, then each licence file exists and is not empty.
func TestLicenceFilesExist(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// Given a clone of the repository, when the copies are compared, then each equals the root file.
func TestLicenceCopiesMatchTheRoot(t *testing.T) {
	for _, name := range licenceFiles {
		want := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the repository root file", name)
		}
	}
}
