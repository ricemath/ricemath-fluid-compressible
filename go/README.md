# fluidcompressible

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-compressible.svg)](https://pkg.go.dev/ricemath.com/fluid-compressible)

This package calculates one-dimensional compressible flow of a perfect gas with constant gamma. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/fluid-compressible@latest
```

Use the Go version of the `go` line of [go.mod](go.mod). The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	fluidcompressible "ricemath.com/fluid-compressible"
)

func main() {
	ratio, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("T0/T: %.10g\n", ratio)
}
```

```text
T0/T: 1
```

## Functions

Each function returns `(T, error)`. `T` is `float32` or `float64`.

| Name | Meaning |
| --- | --- |
| `Isentropic*` | Isentropic ratios (area, density, pressure, temperature) and the Mach number from each ratio |
| `NormalShock*` | Normal shock ratios, the downstream Mach number, the Pitot ratio and the inverse functions |
| `ObliqueShock*` | Oblique shock deflection, wave angle, downstream Mach number and limit angles |
| `ExpansionFanMach`, `PrandtlMeyerAngle`, `PrandtlMeyerMach`, `PrandtlMeyerMaxAngle`, `MachAngle` | Prandtl-Meyer expansion and Mach angle |
| `Fanno*` | Fanno flow ratios, the friction parameter and the inverse functions |
| `Rayleigh*` | Rayleigh flow ratios and the inverse functions |
| `Float` | Type set `~float32 \| ~float64` |
| `Regime`, `ShockBranch` | Explicit branch choice |
| `Version` | Version of the Rust crate |

The full list of 50 functions is in [docs/go.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/go.md).

## Errors

An error is `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError`. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNoConvergence`. Use `errors.As` to read the fields.

## Accuracy

The Go tests keep each result within the tolerance of its generated fixture row. The bound is `|result - oracle| <= k * eps * scale`. Go results can differ from Rust results in the last bits.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-compressible
- https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
