package Math::RiceMath::FluidCompressible::FFI;
use strict;
use warnings;
our $VERSION = 'v0.1.2';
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

# Layouts of rm_measured_out and rm_measured_out_f32 (the f64 record has 4 bytes of tail padding).
{

    package Math::RiceMath::FluidCompressible::FFI::MeasuredOut;    ## no critic (Modules::ProhibitMultiplePackages) -- internal ABI record stays with its loader
    use FFI::Platypus::Record;
    record_layout_1( double => 'value', double => 'std_dev', sint32 => 'note', sint32 => 'pad' );

    package Math::RiceMath::FluidCompressible::FFI::MeasuredOutF32;    ## no critic (Modules::ProhibitMultiplePackages) -- internal ABI record stays with its loader
    use FFI::Platypus::Record;
    record_layout_1( float => 'value', float => 'std_dev', sint32 => 'note' );
}
my $LIB_VAR     = 'RICEMATH_COMPRESSIBLE_LIB';
my $OLD_LIB_VAR = 'RICEMATH_FLUID_COMPRESSIBLE_LIB';
my $RELEASES    = 'https://github.com/ricemath/ricemath-fluid-compressible/releases';
my $FFI;

# The file names of the C library on a platform, as a list.
sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_fluid_compressible_capi.dll libricemath_fluid_compressible_capi.dll)
        if $os eq 'MSWin32';
    return ('libricemath_fluid_compressible_capi.dylib') if $os eq 'darwin';
    return ('libricemath_fluid_compressible_capi.so');
}

# The first existing file of the names in a list of directories, or undef.
sub _scan {
    my ( $names, @dirs ) = @_;
    for my $dir ( grep { defined && length } @dirs ) {
        for my $name ( @{$names} ) {
            my $file = File::Spec->catfile( $dir, $name );
            return $file if -f $file;
        }
    }
    return;
}

sub _path_dirs {
    my ($os) = @_;
    my $sep  = $os eq 'MSWin32' ? q{;}     : q{:};
    my @vars = $os eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    return map { split /\Q$sep\E/msx, $_ // q{} } map { $ENV{$_} } @vars;
}

sub _alien {
    my ($names) = @_;
    my $file = eval {
        require Alien::RiceMath;
        my %want = map { $_ => 1 } @{$names};
        my @cand;
        if ( Alien::RiceMath->can('library_for') ) {
            my $one = Alien::RiceMath->library_for('ricemath_fluid_compressible_capi');
            push @cand, $one if defined $one;
        }
        else {
            push @cand, Alien::RiceMath->dynamic_libs;
        }
        my ($hit) = grep { -f $_ && $want{ File::Basename::basename($_) } } @cand;
        $hit;
    };
    return $file if defined $file;
    return;
}

sub _checklib {
    my $file = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_fluid_compressible_capi' );
    };
    return $file if defined $file && -f $file;
    return;
}

sub _not_found {
    my ( $names, $env_text, $built ) = @_;
    Math::RiceMath::FluidCompressible::Error::LibraryNotFound->throw(
        kind_name => 'LibraryNotFound',
        reason    => "library not found: \$$LIB_VAR ($env_text), file $names->[0], $built;"
            . " get a prebuilt archive from $RELEASES",
    );
    return;
}

sub library_path {
    my ($os) = @_;
    $os //= $^O;
    my @names = library_names($os);
    my $root  = File::Spec->catdir( File::Basename::dirname(__FILE__), ( File::Spec->updir ) x 5 );
    my $built = File::Spec->catfile( $root, 'target', 'release', $names[-1] );

    # (a) The variable. A path that does not exist is an error at once.
    my $env = $ENV{$LIB_VAR};
    $env = $ENV{$OLD_LIB_VAR} if !( defined $env && length $env );
    if ( defined $env && length $env ) {
        return $env if -f $env;
        return _not_found( \@names, $env, $built );
    }

    # (b) Alien::RiceMath, (c) share directory, (d) FFI::CheckLib and system paths, (e) the build.
    my $found = _alien( \@names );
    return $found if defined $found;
    $found = _scan( \@names,
        map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-FluidCompressible) ) }
            @INC );
    return $found if defined $found;
    $found = _checklib();
    return $found if defined $found;
    $found = _scan( \@names, _path_dirs($os),
        $os eq 'MSWin32' ? () : qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
    return $found if defined $found;
    return $built if -f $built;
    return _not_found( \@names, 'unset', $built );
}

sub ffi {
    return $FFI ||= FFI::Platypus->new( api => 2, lib => library_path() );
}

1;
__END__

=head1 NAME

Math::RiceMath::FluidCompressible::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the shared library. The order is: C<RICEMATH_COMPRESSIBLE_LIB>
(C<RICEMATH_FLUID_COMPRESSIBLE_LIB> is the old name), L<Alien::RiceMath> if installed (only a file of this module's name is taken),
the share directory, L<FFI::CheckLib> if installed, the library path variables and
standard directories, and C<target/release> under the repository root.
The file is a C<.so>, C<.dylib> or C<.dll> file for the platform. Makes the L<FFI::Platypus> object and the record of the error detail.

=cut
