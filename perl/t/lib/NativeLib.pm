package NativeLib;
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::FFI ();

# The skip reason for a test that needs the C library, or undef when the library is found.
sub skip_reason {
    my $path = eval { Math::RiceMath::FluidCompressible::FFI::library_path() };
    return if defined $path;
    return
        'the ricemath-fluid-compressible-capi C library is not installed: set RICEMATH_COMPRESSIBLE_LIB'
        . ' to its file; get a prebuilt library at'
        . ' https://github.com/ricemath/ricemath-fluid-compressible/releases';
}

1;
