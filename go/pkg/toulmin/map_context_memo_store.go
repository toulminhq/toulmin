//ff:func feature=engine type=engine control=sequence
//ff:what memoStore — the rule result memo a MapContext carries (memoHolder)
package toulmin

// memoStore returns the context's rule result memo.
func (c *MapContext) memoStore() *ruleMemo { return c.memo }
