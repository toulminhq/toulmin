//ff:func feature=engine type=engine control=sequence
//ff:what TestGraphRule — registers the rule with its role and memo key; a duplicate registration panics
package toulmin

import "testing"

func TestGraphRule(t *testing.T) {
	g := NewGraph("g")
	r := g.Rule(MemoCountedRule)
	meta := g.rules[r.idx]
	if g.roles[r.id] != "rule" || meta.memoKey != memoKeyOf(MemoCountedRule) || meta.memoKey == 0 || meta.Qualifier != 1.0 {
		t.Fatalf("registration: %#v role %q", meta, g.roles[r.id])
	}
	defer func() {
		if recover() == nil {
			t.Fatal("duplicate registration must panic")
		}
	}()
	g.Rule(MemoCountedRule)
}
