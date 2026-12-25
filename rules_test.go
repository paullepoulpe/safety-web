package safetyweb

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/microsoft/TypeScript/tsc/shim/ast"
	"github.com/microsoft/TypeScript/tsc/shim/ast/host"
	q "github.com/paullepoulpe/tsqr"
)

func summary(src string, r q.Result) string {
	var b strings.Builder
	for _, f := range r.Findings {
		action := ""
		if f.Fix != nil {
			action = " fix"
		}
		for _, s := range f.Suggestions {
			action += fmt.Sprintf("\n    %s", s.Title)
			if s.Preferred {
				action += " *"
			}
		}
		if f.Withheld != "" {
			action += "\n    withheld: " + f.Withheld
		}
		fmt.Fprintf(&b, "%d %s %s%s\n", strings.Count(src[:f.Start], "\n")+1, f.Rule, f.Confidence, action)
	}
	return b.String() + fmt.Sprintf("skipped %d\n", r.Skipped)
}

// The Rust engine is tested against the same expectations.
func TestPolicy(t *testing.T) {
	file, err := filepath.Abs("testdata/safety-web/input.ts")
	if err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	src := string(data)
	compare := func(name string, r q.Result) {
		want, err := os.ReadFile("testdata/safety-web/" + name + ".txt")
		if got := summary(src, r); err != nil || got != string(want) {
			t.Errorf("%s: %v\n%s", name, err, got)
		}
	}
	if os.Getenv("UPDATE") != "" {
		compare = func(name string, r q.Result) {
			os.WriteFile("testdata/safety-web/"+name+".txt", []byte(summary(src, r)), 0o644)
		}
	}
	compare("syntax", Engine().Scan(q.Parse(file, src), nil))
	program, err := host.Open("", []string{file}, 1)
	if err != nil {
		t.Fatal(err)
	}
	host.Each(program, []string{file}, func(_ int, f *ast.SourceFile, c *host.Checker) {
		r := Engine().Scan(f, c)
		compare("typed", r)
		got, err := q.Apply(file, src, q.Fixes(r.Findings, true))
		if os.Getenv("UPDATE") != "" {
			os.WriteFile("testdata/safety-web/fixed.txt", []byte(got), 0o644)
		}
		want, _ := os.ReadFile("testdata/safety-web/fixed.txt")
		if err != nil || got != string(want) {
			t.Errorf("fixed: %v\n%s", err, got)
		}
	})
}
