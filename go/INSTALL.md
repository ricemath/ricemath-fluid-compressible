# Install

## Requirements

- Go version of the `go` line of [go.mod](go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/fluid-compressible@latest
```

For a fixed version, use `@v0.1.1`.

Import the package:

```go
import "ricemath.com/fluid-compressible"
```

## Check

```go
package main

import (
	"fmt"

	fluidcompressible "ricemath.com/fluid-compressible"
)

func main() {
	r, _ := fluidcompressible.IsentropicTemperatureRatio(1.4, 0.0)
	fmt.Println(r)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads it from version 1.25.

## Offline builds

Run `go mod vendor` once with network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd ricemath-fluid-compressible/go
go test ./...
```

The tests that need the repository run only in a clone.

## Maintainers

The folder `cgo` holds an optional package. It needs a C compiler and the Rust static library. Its build tag is `ricemath_capi`.
