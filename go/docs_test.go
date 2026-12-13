package physstats

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given marked examples, when documentation is checked, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	for _, problem := range docsExampleProblems(doc, source) {
		t.Error(problem)
	}
}

func docsExampleProblems(doc, source string) []string {
	var problems []string
	var outputs []string
	examples := regexp.MustCompile(`(?m:^)func (Example\w+)\(\) \{\n(?s:(.*?))(?m:^)\}`).FindAllStringSubmatch(source, -1)
	marked := 0
	for _, example := range examples {
		_, rest, ok := strings.Cut(example[2], "\t// docs:start\n")
		if !ok {
			continue
		}
		marked++
		code, _, ended := strings.Cut(rest, "\t// docs:end\n")
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !ended || !strings.Contains(doc, "```go\n"+code+"```") {
			problems = append(problems, example[1]+": marked code differs from docs/go.md")
		}
		_, output, ok := strings.Cut(example[2], "\t// Output:\n")
		if !ok {
			problems = append(problems, example[1]+": missing Output block")
			continue
		}
		for _, line := range strings.Split(strings.TrimSuffix(output, "\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
	}
	if marked != 2 {
		problems = append(problems, fmt.Sprintf("want 2 marked examples, got %d", marked))
	}
	const marker = "<!-- expected output of go/example_test.go -->\n\n```text\n"
	prefix, rest, ok := strings.Cut(doc, marker)
	if !ok {
		return append(problems, "docs/go.md: missing expected output block")
	}
	output, _, closed := strings.Cut(rest, "\n```")
	if !closed {
		return append(problems, "docs/go.md: unclosed expected output block")
	}
	lines := strings.Split(output, "\n")
	if len(lines) != len(outputs) {
		problems = append(problems, fmt.Sprintf("docs/go.md: want %d output lines, got %d", len(outputs), len(lines)))
	}
	firstLine := strings.Count(prefix+marker, "\n") + 1
	for i, want := range outputs {
		if i < len(lines) && lines[i] != want {
			problems = append(problems, fmt.Sprintf("docs/go.md:%d: output got %q, want %q", firstLine+i, lines[i], want))
		}
	}
	return problems
}

// Given the port coverage map, when reading the API document, then every Go function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "limits_test.go")
	_, ports, ok := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !ok {
		t.Fatal("missing Rust-to-Go coverage map")
	}
	ports, _, _ = strings.Cut(ports, "\n\tdata,")
	names := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z0-9]+)\[float64\]`).FindAllStringSubmatch(ports, -1)
	if len(names) != 30 {
		t.Fatalf("want 30 mapped functions, got %d", len(names))
	}
	for _, name := range names {
		for _, identifier := range name[1:] {
			if !strings.Contains(doc, "`"+identifier+"`") {
				t.Errorf("docs/go.md: missing %s", identifier)
			}
		}
	}
}

// Given documentation drift, when checking examples, then the changed line or block is identified.
func TestDocsGoRejectsDrift(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	for _, tc := range []struct {
		name, old, replacement, diagnostic string
	}{
		{"output", "Z = 0\n", "Z = 1\n", "output got \"Z = 1\", want \"Z = 0\""},
		{"code", "physstats.AsimovDiscoveryZ(0.0, 1.0)", "physstats.AsimovDiscoveryZ(1.0, 1.0)", "ExampleAsimovDiscoveryZ: marked code differs"},
		{"missing output", "<!-- expected output of go/example_test.go -->", "", "missing expected output block"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			changed := strings.Replace(doc, tc.old, tc.replacement, 1)
			if changed == doc {
				t.Fatal("mutation did not change documentation")
			}
			problems := strings.Join(docsExampleProblems(changed, source), "\n")
			if !strings.Contains(problems, tc.diagnostic) {
				t.Fatalf("want %q in %q", tc.diagnostic, problems)
			}
			if tc.name == "output" {
				line := strings.Count(strings.Split(changed, tc.replacement)[0], "\n") + 1
				if !strings.Contains(problems, fmt.Sprintf("docs/go.md:%d:", line)) {
					t.Fatalf("missing changed line %d: %s", line, problems)
				}
			}
		})
	}
}

var docsReadmeSections = []string{
	"# physstats, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
	"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
}

// Given go/README.md, when sections are listed, then they are the required ones in order.
func TestDocsReadmeSectionsInOrder(t *testing.T) {
	readme := readDocsFile(t, "README.md")
	at := 0
	for _, h := range docsReadmeSections {
		i := strings.Index(readme[at:], "\n"+h+"\n")
		if i < 0 && at == 0 && strings.HasPrefix(readme, h+"\n") {
			i = -1
		} else if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		at += i + 1 + len(h)
	}
}

func docsReadmeExampleProblems(readme, source string) []string {
	var problems []string
	_, rest, ok := strings.Cut(source, "\t// docs:start\n")
	if !ok {
		return []string{"example_test.go: no marked example"}
	}
	code, rest, _ := strings.Cut(rest, "\t// docs:end\n")
	_, output, _ := strings.Cut(rest, "\t// Output:\n")
	var want []string
	for _, line := range strings.Split(output, "\n") {
		if !strings.HasPrefix(line, "\t// ") {
			break
		}
		want = append(want, strings.TrimPrefix(line, "\t// "))
	}
	_, block, ok := strings.Cut(readme, "```go\npackage main\n")
	block = "package main\n" + block
	if !ok {
		return []string{"README.md: no go block"}
	}
	block, _, _ = strings.Cut(block, "```")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok || !strings.HasSuffix(body, "}\n") || strings.TrimSuffix(body, "}\n") != code {
		problems = append(problems, "README.md: go block differs from the first marked example")
	}
	prefix, text, ok := strings.Cut(readme, "```text\n")
	if i := strings.Index(readme, "```go\npackage main\n"); i >= 0 {
		prefix, text, ok = strings.Cut(readme[i:], "```text\n")
		prefix = readme[:i] + prefix
	}
	if !ok {
		return append(problems, "README.md: no text block")
	}
	text, _, _ = strings.Cut(text, "\n```")
	got := strings.Split(text, "\n")
	first := strings.Count(prefix, "\n") + 2
	if len(got) != len(want) {
		problems = append(problems, fmt.Sprintf("README.md: want %d output lines, got %d", len(want), len(got)))
	}
	for i, w := range want {
		if i < len(got) && got[i] != w {
			problems = append(problems, fmt.Sprintf("README.md:%d: output got %q, want %q", first+i, got[i], w))
		}
	}
	return problems
}

// Given go/README.md, when compared with the first marked example, then code and output agree.
func TestDocsReadmeHoldsTheExample(t *testing.T) {
	for _, p := range docsReadmeExampleProblems(readDocsFile(t, "README.md"), readDocsFile(t, "example_test.go")) {
		t.Error(p)
	}
}

// Given a changed output block, when compared, then the failing line is named.
func TestDocsReadmeRejectsOutputDrift(t *testing.T) {
	readme := readDocsFile(t, "README.md")
	changed := strings.Replace(readme, "```text\nZ = 0\n", "```text\nZ = 1\n", 1)
	if changed == readme {
		t.Fatal("mutation did not change README.md")
	}
	problems := strings.Join(docsReadmeExampleProblems(changed, readDocsFile(t, "example_test.go")), "\n")
	line := strings.Count(strings.Split(changed, "Z = 1\n")[0], "\n") + 1
	if !strings.Contains(problems, fmt.Sprintf("README.md:%d: output got \"Z = 1\"", line)) {
		t.Fatalf("missing line %d: %s", line, problems)
	}
}

// Given the guide files, when links are read, then each is relative to a file in go/ or starts with https://.
func TestDocsLinksAreValid(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	code := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`")
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(code.ReplaceAllString(readDocsFile(t, name), ""), -1) {
			target := m[1]
			if strings.HasPrefix(target, "#") {
				continue
			}
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: bad link %q", name, target)
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when the top version is read, then it equals Version and the tag form is named.
func TestDocsChangelogTopVersion(t *testing.T) {
	log := readDocsFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

// Given the files of go/, when searched, then none names a replace line or the old path.
func TestDocsNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" || !strings.HasSuffix(e.Name(), ".md") && !strings.HasSuffix(e.Name(), ".go") {
			continue
		}
		text := readDocsFile(t, e.Name())
		if regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/phys-stats`).MatchString(text) ||
			strings.Contains(text, "github.com/ricemath/ricemath-phys-stats-rust/go") {
			t.Errorf("%s: names a replace line or the old path", e.Name())
		}
	}
}
