//ff:func feature=engine type=util control=sequence
//ff:what TestSpecsInput — finds an InSpec by name, skipping an OutSpec of the same name; none found
package toulmin

import "testing"

func TestSpecsInput(t *testing.T) {
	specs := Specs{OutSpec{Name: "a"}, InSpec{Name: "b"}, InSpec{Name: "a", Value: 1}}
	if in, found := specs.input("a"); !found || in.Value != 1 {
		t.Fatalf("found: %v %v", in, found)
	}
	if _, found := specs.input("none"); found {
		t.Fatal("none")
	}
}
