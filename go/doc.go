// Package fluidcompressible calculates one-dimensional compressible flow of a
// perfect gas with constant gamma. It ports the Rust crate
// ricemath-fluid-compressible of the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Conventions
//
// Ratios have no unit. Angles are in radians. The parameter 4 f L* / D uses
// the Fanning friction factor f. The Darcy factor is 4 f. A star denotes the
// sonic state of the same flow. Index 0 denotes the stagnation state.
//
// # Types
//
// Each computing function returns a value and an error. The type set [Float]
// is ~float32 | ~float64. The type [Regime] selects the subsonic or
// supersonic branch. The type [ShockBranch] selects the weak or strong
// branch. The constant [Version] is the version of the Rust crate.
//
// # Errors
//
// An error is one of three types: [InvalidInputError], [NoValueError] and
// [NoConvergenceError]. Test the kind with [errors.Is] and the sentinels
// [ErrInvalidInput], [ErrNoValue] and [ErrNoConvergence]. Read the fields
// with [errors.As].
//
// # Examples
//
// See the examples in example_test.go and the file docs/go.md of the
// repository.
package fluidcompressible
