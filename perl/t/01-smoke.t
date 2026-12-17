package main;

use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use NativeLib ();
use Math::RiceMath::FluidCompressible::FFI;

my $FFI = 'Math::RiceMath::FluidCompressible::FFI';
my $E   = 'Math::RiceMath::FluidCompressible::Error';

# Given a platform name, the loader lists the file names of that platform.
is( [ $FFI->can('library_names')->('linux') ],
    ['libricemath_fluid_compressible_capi.so'],
    'Linux file name'
);
is( [ $FFI->can('library_names')->('darwin') ],
    ['libricemath_fluid_compressible_capi.dylib'],
    'macOS file name'
);
is( [ $FFI->can('library_names')->('MSWin32') ],
    [qw(ricemath_fluid_compressible_capi.dll libricemath_fluid_compressible_capi.dll)],
    'Windows file names'
);

# Given a missing path in the variable, the loader throws at once.
{
    local $ENV{RICEMATH_COMPRESSIBLE_LIB} = '/nonexistent/ricemath/lib.so';
    my $err = dies { $FFI->can('library_path')->() };
    isa_ok( $err, ["${E}::LibraryNotFound"], 'LibraryNotFound' );
    like( "$err", qr{RICEMATH_COMPRESSIBLE_LIB}msx, 'names the variable' );
    ok( index( "$err", 'https://github.com/ricemath/ricemath-fluid-compressible/releases' ) >= 0,
        'names the release URL' );
}

# Given a found library, public functions give values.
my $lib = eval { $FFI->can('library_path')->() };
if ( !defined $lib ) {
    diag NativeLib::skip_reason();
}
else {
    require Math::RiceMath::FluidCompressible;
    my $ratio = Math::RiceMath::FluidCompressible::isentropic_temperature_ratio( 1.4, 1.0 );
    ok( abs( $ratio - 1.2 ) < 1e-12, 'isentropic temperature ratio at Mach 1' );
    my $m = Math::RiceMath::FluidCompressible::mach_angle(2.0);
    ok( abs( $m - atan2( 1, sqrt 3 ) ) < 1e-12, 'Mach angle at Mach 2' );
    my $err = dies { Math::RiceMath::FluidCompressible::isentropic_temperature_ratio( 0.5, 1.0 ) };
    ok( defined $err, 'invalid gamma throws' );
}

done_testing;
1;
