package Math::RiceMath::FluidCompressible::FFI;

use strict;
use warnings;
use feature 'state';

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

# Make a sub for one C function. $types: argument types before the out pointer and detail.
sub make_function {
    my ( $c_name, $arg_types, $float ) = @_;
    my $f = ffi()->function(
        $c_name => [
            @{$arg_types},
            ( $float eq 'float' ? 'float*' : 'double*' ),
            'record(Math::RiceMath::FluidCompressible::FFI::Detail)*'
        ] => 'sint32'
    );
    return $f;
}

sub error_kind_name {
    my ($code) = @_;
    state $f = ffi()->function( rm_comp_error_kind_name => ['sint32'] => 'string' );
    return $f->call($code);
}

sub error_kind {
    my ($code) = @_;
    state $f = ffi()->function( rm_comp_error_kind => ['sint32'] => 'sint32' );
    return $f->call($code);
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidCompressible::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the shared library (C<RICEMATH_FLUID_COMPRESSIBLE_LIB>, else
C<target/release/libricemath_fluid_compressible_capi.so> under the repository root),
makes the L<FFI::Platypus> object and the record of the error detail.

=head1 FUNCTIONS

=head2 library_path

The path of the library. Dies with C<::Error::LibraryNotFound> when it is missing.

=head2 ffi

The L<FFI::Platypus> object, made once.

=head2 make_function

Binds one C function: name, argument types, C<float> or C<double>.

=head2 error_kind_name

The name of the kind of a code, from the C library.

=head2 error_kind

The kind of a code, from the C library.

=cut
