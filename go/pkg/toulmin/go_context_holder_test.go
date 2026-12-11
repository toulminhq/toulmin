//ff:type feature=engine type=model
//ff:what goContextHolder — test toulmin Context that is also a context.Context
package toulmin

import "context"

type goContextHolder struct {
	context.Context
	*MapContext
}
