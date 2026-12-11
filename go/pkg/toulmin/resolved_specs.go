//ff:func feature=engine type=util control=iteration dimension=1
//ff:what resolvedSpecs — specs with each InSpec's ctx path or nested CtxRefs replaced by current values (memo key)
package toulmin

// resolvedSpecs returns specs as the rule will see them now: each InSpec
// with a Path whose value is present becomes a literal InSpec of that value,
// and each literal has its CtxRefs resolved. An absent path, or a literal
// with a CtxRef that does not resolve, is kept as is (so it never shares a
// memo entry with a literal nil: Arg reads the two differently).
// Other Specs are unchanged. The rule result memo compares these, so two
// calls whose inputs resolve to equal values are the same computation.
func resolvedSpecs(ctx Context, specs Specs) Specs {
	out := make(Specs, len(specs))
	for i, sp := range specs {
		out[i] = sp
		in, isIn := sp.(InSpec)
		if !isIn {
			continue
		}
		if v, ok, missing := in.resolve(ctx); ok && len(missing) == 0 {
			out[i] = InSpec{Name: in.Name, Value: v}
		}
	}
	return out
}
