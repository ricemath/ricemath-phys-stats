package physstats

import (
	"bytes"
	"errors"
	"io"
	"os"
	"testing"
)

var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that each license file is in the module folder and not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseNames {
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

// TestLicenseFilesEqualRoot checks that each copy equals the root file.
func TestLicenseFilesEqualRoot(t *testing.T) {
	for _, name := range licenseNames {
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
func readLocal(name string) (data []byte, err error) {
	root, err := os.OpenRoot(".")
	if err != nil {
		return nil, err
	}
	defer func() { err = errors.Join(err, root.Close()) }()
	f, err := root.Open(name)
	if err != nil {
		return nil, err
	}
	defer func() { err = errors.Join(err, f.Close()) }()
	return io.ReadAll(f)
}
