//ff:func feature=engine type=util control=iteration dimension=1
//ff:what Specs.input — finds the InSpec named name
package toulmin

// input returns the InSpec named name; found is false when there is none
// (an OutSpec of the same name does not count).
func (s Specs) input(name string) (in InSpec, found bool) {
	for _, sp := range s {
		if in, found = sp.(InSpec); found && in.Name == name {
			return in, true
		}
	}
	return InSpec{}, false
}
