package physstats

import (
	"bytes"
	"io"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := readLocal(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the root file.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			copyData, err := readLocal(name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(root, copyData) {
				t.Fatalf("%s: copy in go/ differs from the root file", name)
			}
		})
	}
}

// readLocal reads a file of the module folder through a root handle, so the name cannot leave the folder.
func readLocal(name string) ([]byte, error) {
	root, err := os.OpenRoot(".")
	if err != nil {
		return nil, err
	}
	defer func() { _ = root.Close() }()
	f, err := root.Open(name)
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	return io.ReadAll(f)
}
