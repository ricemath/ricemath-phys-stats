package physstats

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func unindent(s string) string {
	return strings.TrimPrefix(strings.ReplaceAll(s, "\n  ", "\n"), "  ")
}

// Given each function example of go/README.md, when the examples run as one program, then each printed result equals the block after it.
func TestDocsReadmeFunctionExamplesRun(t *testing.T) {
	readme := readDocsFile(t, "README.md")
	pattern := regexp.MustCompile("(?s)\n {2}`{3}go\n(.*?)\n {2}`{3}\n{2} {2}`{3}text\n(.*?)\n {2}`{3}\n")
	found := pattern.FindAllStringSubmatch(readme, -1)
	if len(found) < 30 {
		t.Fatalf("want at least 30 function examples, got %d", len(found))
	}
	var src, calls strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\tphysstats \"ricemath.com/phys-stats\"\n)\n\n")
	src.WriteString("var _ = errors.Is\nvar _ = math.Pi\nvar _ = physstats.Version\n\n")
	for i, f := range found {
		n := strconv.Itoa(i)
		src.WriteString("func ex" + n + "() {\n" + unindent(f[1]) + "\n}\n\n")
		calls.WriteString("\tfmt.Println(\"=== " + n + "\")\n\tex" + n + "()\n")
	}
	src.WriteString("func main() {\n" + calls.String() + "}\n")
	dir := t.TempDir()
	abs, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	mod := "module docsrun\n\ngo 1.24\n\nrequire ricemath.com/phys-stats v0.0.0\n\nreplace ricemath.com/phys-stats => " + abs + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": src.String()} {
		if writeErr := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); writeErr != nil {
			t.Fatal(writeErr)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run: %v\n%s", err, out)
	}
	parts := strings.Split(string(out), "=== ")[1:]
	if len(parts) != len(found) {
		t.Fatalf("want %d outputs, got %d", len(found), len(parts))
	}
	for i, f := range found {
		_, got, _ := strings.Cut(parts[i], "\n")
		if strings.TrimSpace(got) != strings.TrimSpace(unindent(f[2])) {
			t.Errorf("example %d: got %q, want %q", i, got, unindent(f[2]))
		}
	}
}
