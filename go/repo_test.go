package physstats

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot finds the folder above the folder that holds go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s", rel)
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

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}
