//ff:func feature=engine type=analyzer control=iteration dimension=1
//ff:what TestToulminQualifier — own package, default import, renamed import, and absent import
package toulmin

import (
	"go/parser"
	"go/token"
	"testing"
)

func TestToulminQualifier(t *testing.T) {
	q := "\"" + toulminImportPath + "\""
	cases := map[string]string{
		"package toulmin\n":                        "",
		"package p\nimport (\"fmt\"\n" + q + ")\n": "toulmin",
		"package p\nimport tm " + q + "\n":         "tm",
		"package p\nimport \"fmt\"\n":              "-",
	}
	for src, want := range cases {
		f, err := parser.ParseFile(token.NewFileSet(), "a.go", src, parser.ImportsOnly)
		if err != nil {
			t.Fatal(err)
		}
		if got := toulminQualifier(f); got != want {
			t.Errorf("%q: got %q want %q", src, got, want)
		}
	}
}
