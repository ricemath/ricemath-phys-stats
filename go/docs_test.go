package physstats

import (
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	var data []byte
	var err error
	switch path {
	case "../docs/go.md":
		data, err = os.ReadFile("../docs/go.md")
	case "example_test.go":
		data, err = os.ReadFile("example_test.go")
	case "limits_test.go":
		data, err = os.ReadFile("limits_test.go")
	default:
		t.Fatalf("unsupported document check path: %s", path)
	}
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given marked examples, when documentation is checked, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readDocsFile(t, "../docs/go.md")
	source := readDocsFile(t, "example_test.go")
	for _, problem := range docsExampleProblems(doc, source) {
		t.Error(problem)
	}
}

func docsExampleProblems(doc, source string) []string {
	var problems []string
	var outputs []string
	examples := regexp.MustCompile(`(?ms)^func (Example\w+)\(\) \{\n(.*?)^\}`).FindAllStringSubmatch(source, -1)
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
	doc := readDocsFile(t, "../docs/go.md")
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
	doc := readDocsFile(t, "../docs/go.md")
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
