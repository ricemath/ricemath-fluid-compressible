// Package fluidcompressible provides one-dimensional compressible flow of a
// perfect gas. It ports the Rust crate ricemath-fluid-compressible in this
// repository. Ratios have no unit; angles are in radians. The parameter 4 f L* / D
// uses the Fanning friction factor f (the Darcy factor is 4 f). A star denotes
// the sonic state of the same flow, and index 0 denotes the stagnation state.
package fluidcompressible

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float is a supported floating-point type, including named Go types.
type Float interface {
	~float32 | ~float64
}
