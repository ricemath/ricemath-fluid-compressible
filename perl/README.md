# Math::RiceMath::FluidCompressible

This module calculates compressible-flow relations for a perfect gas.
It covers isentropic flow, Fanno flow, Rayleigh flow, normal shocks, oblique shocks and Prandtl-Meyer expansion.
It binds the ricemath C library with FFI::Platypus.

## Install

When you install with `cpanm`, it installs the C library through Alien::RiceMath. Without it, get a prebuilt archive from
<https://github.com/ricemath/ricemath-fluid-compressible/releases>.

Install the package with this command:

```sh
cpanm Math::RiceMath::FluidCompressible
```

If the registry does not have this version, build it from the source using the
[source steps](https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/perl.md#install).

```sh
cargo build --release -p ricemath-fluid-compressible-capi
export PERL5LIB="$PWD/perl/lib"
export RICEMATH_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

On macOS the file is a `.dylib`. On Windows the file is a `.dll`.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio);

print isentropic_pressure_ratio( 1.4, 2.0 ), "\n";
```

## Documents

See [docs/perl.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/perl.md).
