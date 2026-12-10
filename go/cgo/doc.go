// Package fluidcompressiblecgo calls the Rust compressible-flow library through
// its C ABI. It requires cgo, a C compiler, and the release static library built
// with cargo build --release -p ricemath-fluid-compressible-capi.
//
// It covers all 50 Rust computing functions: float64 functions use the pure Go
// names, and float32 functions add F32. All current Rust computing functions have
// C entry points; none are restricted to the pure Go package. Regime, ShockBranch,
// and the three typed errors come from package fluidcompressible.
//
// The pure Go package is the default choice. Use this optional package when the
// result must have the exact bits of the Rust implementation for the same inputs.
// This package is for tests in a clone of the repository. Build the C library
// first (cargo build --release of the capi crate, as tools/gate.sh does), then
// run go test -tags ricemath_capi ./cgo/... in go/. It does not work from the
// module cache.
//
// With cgo disabled, only this documentation file is built; no computing API exists.
package fluidcompressiblecgo
