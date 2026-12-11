//ff:func feature=engine type=engine control=sequence
//ff:what call — runs a rule once per key, value-equal specs, and Context generation; others reuse or wait
package toulmin

import "time"

// call returns the memoized result of fn(ctx, specs) for key, running fn
// (through timedCall) only when no call with value-equal resolved specs
// (the specs' inputs as fn will read them now) is recorded. A
// concurrent caller of the same call waits for the first one instead of
// running fn again. The recorded duration is the one measured when fn ran.
func (m *ruleMemo) call(key uintptr, fn func(Context, Specs) (float64, any), ctx Context, specs, resolved Specs) (float64, any, time.Duration, error) {
	e, owner := m.claim(key, resolved)
	if !owner {
		<-e.done
		return e.verdict, e.evidence, e.dur, e.err
	}
	v, evidence, dur, err := timedCall(fn, ctx, specs)
	m.settle(e, v, evidence, dur, err)
	return v, evidence, dur, err
}
