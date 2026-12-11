//ff:func feature=engine type=engine control=sequence
//ff:what timedCall — safeCall that also measures how long the rule function ran
package toulmin

import "time"

// timedCall runs fn through safeCall and returns its wall-clock duration.
func timedCall(fn func(Context, Specs) (float64, any), ctx Context, specs Specs) (float64, any, time.Duration, error) {
	start := time.Now()
	v, evidence, err := safeCall(fn, ctx, specs)
	return v, evidence, time.Since(start), err
}
