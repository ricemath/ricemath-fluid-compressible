package Math::RiceMath::FluidCompressible::FFI;
use strict;
use warnings;
our $VERSION = '0.1.0';
use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::FluidCompressible::Error;

# Layout of rm_comp_error_detail in the header (field order and types).
{

    package Math::RiceMath::FluidCompressible::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- internal ABI record stays with its loader
    use FFI::Platypus::Record;
    record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}
my $LIB_VAR = 'RICEMATH_FLUID_COMPRESSIBLE_LIB';
my $FFI;

sub library_path {
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root
        = File::Spec->catdir(
        File::Basename::dirname( $INC{'Math/RiceMath/FluidCompressible/FFI.pm'} ),
        ( File::Spec->updir ) x 5 );
    my $built = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_fluid_compressible_capi.$suffix" );
    my $env = $ENV{$LIB_VAR};
    return $env if defined $env && length $env && -f $env;
    return $built if !( defined $env && length $env ) && -f $built;
    Math::RiceMath::FluidCompressible::Error::LibraryNotFound->throw(
        kind_name => 'LibraryNotFound',
        reason    => "library not found: \$$LIB_VAR (" . ( $env // 'unset' ) . ") and $built",
    );
    return;
}

sub ffi {
    return $FFI if $FFI;
    $FFI = FFI::Platypus->new( api => 2, lib => library_path() );
    return $FFI;
}

1;
__END__

=head1 NAME

Math::RiceMath::FluidCompressible::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the shared library (C<RICEMATH_FLUID_COMPRESSIBLE_LIB>, else
C<target/release/libricemath_fluid_compressible_capi.so> under the repository root),
makes the L<FFI::Platypus> object and the record of the error detail.

=cut
