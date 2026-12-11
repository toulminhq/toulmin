//ff:type feature=engine type=model
//ff:what plainContext — test Context that does not embed MapContext (no memo)
package toulmin

type plainContext struct{ m map[string]any }
