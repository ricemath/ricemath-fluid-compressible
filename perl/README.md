# Math::RiceMath::FluidCompressible

This module calculates compressible-flow relations for a perfect gas.
It covers isentropic flow, Fanno flow, Rayleigh flow, normal shocks, oblique shocks and Prandtl-Meyer expansion.
It binds the ricemath C library with FFI::Platypus.

## Install

When you install with `cpanm`, it installs the C library through Alien::RiceMath. Without it, get a prebuilt archive from
<https://github.com/ricemath/ricemath-fluid-compressible/releases>.

The package is not on CPAN yet. Build it from the source: see the
[source steps](https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/perl.md#install).
When the package is on CPAN, this command installs it:

```sh
cpanm Math::RiceMath::FluidCompressible
export RICEMATH_COMPRESSIBLE_LIB=/path/to/libricemath_fluid_compressible_capi.so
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
