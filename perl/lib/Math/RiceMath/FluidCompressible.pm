package Math::RiceMath::FluidCompressible;

use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::FluidCompressible::Error;
use Math::RiceMath::FluidCompressible::FFI;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK;

# One line for each function: name (the C name adds rm_comp_), then the argument names.
my @TABLE = (
    [ isentropic_temperature_ratio           => qw(gamma mach) ],
    [ isentropic_pressure_ratio              => qw(gamma mach) ],
    [ isentropic_density_ratio               => qw(gamma mach) ],
    [ isentropic_area_ratio                  => qw(gamma mach) ],
    [ fanno_temperature_ratio                => qw(gamma mach) ],
    [ fanno_pressure_ratio                   => qw(gamma mach) ],
    [ fanno_density_ratio                    => qw(gamma mach) ],
    [ fanno_velocity_ratio                   => qw(gamma mach) ],
    [ fanno_total_pressure_ratio             => qw(gamma mach) ],
    [ fanno_friction_parameter               => qw(gamma mach) ],
    [ fanno_mach_from_friction_parameter     => qw(gamma value regime) ],
    [ fanno_mach_from_total_pressure_ratio   => qw(gamma ratio regime) ],
    [ fanno_mach_from_temperature_ratio      => qw(gamma ratio) ],
    [ fanno_mach_from_pressure_ratio         => qw(gamma ratio) ],
    [ isentropic_mach_from_temperature_ratio => qw(gamma ratio) ],
    [ isentropic_mach_from_pressure_ratio    => qw(gamma ratio) ],
    [ isentropic_mach_from_density_ratio     => qw(gamma ratio) ],
    [ isentropic_mach_from_area_ratio        => qw(gamma ratio regime) ],
    [ normal_shock_mach                      => qw(gamma mach) ],
    [ normal_shock_pressure_ratio            => qw(gamma mach) ],
    [ normal_shock_density_ratio             => qw(gamma mach) ],
    [ normal_shock_temperature_ratio         => qw(gamma mach) ],
    [ normal_shock_total_pressure_ratio      => qw(gamma mach) ],
    [ normal_shock_pitot_ratio               => qw(gamma mach) ],
);

my %REGIME    = ( subsonic => 0, supersonic => 1 );
my $FFI_CLASS = 'Math::RiceMath::FluidCompressible::FFI';

sub _text {
    my ($text) = @_;
    $text =~ s{[\s\0]+\z}{}msx;
    return $text;
}

sub _throw {
    my ( $code, $d ) = @_;
    my $kind  = $FFI_CLASS->can('error_kind')->($code);
    my $class = $Math::RiceMath::FluidCompressible::Error::KIND_CLASS{$kind}
        || 'Math::RiceMath::FluidCompressible::Error::UnknownError';
    my $set = $d->set;
    my %num;
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $num{$name} = $d->$name if $set & $bit;
        $bit <<= 1;
    }
    return $class->throw(
        status    => $code,
        kind      => $kind,
        kind_name => $FFI_CLASS->can('error_kind_name')->($code),
        field     => _text( $d->field ),
        reason    => _text( $d->reason ),
        position  => ( $code >> 8 ) - 1,
        %num
    );
}

sub _make {
    my ( $name, $args, $float ) = @_;
    my @types = map { $_ eq 'regime' ? 'sint32' : $float } @{$args};
    my $c     = $FFI_CLASS->can('make_function')
        ->( "rm_comp_$name" . ( $float eq 'float' ? '_f32' : q{} ), \@types, $float );
    my $count = scalar @{$args};
    return sub {
        croak "$name needs $count arguments" if @_ != $count;
        my @in  = map { exists $REGIME{ lc( $_ // q{} ) } ? $REGIME{ lc $_ } : $_ } @_;
        my $d   = Math::RiceMath::FluidCompressible::FFI::Detail->new;
        my $out = 0;
        my $rc  = $c->call( @in, \$out, $d );
        _throw( $rc, $d ) if $rc;
        return $out;
    };
}

for my $row (@TABLE) {
    my ( $name, @args ) = @{$row};
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs from one table
    *{$name} = _make( $name, \@args, 'double' );
    *{ $name . '_f32' } = _make( $name, \@args, 'float' );
    push @EXPORT_OK, $name, $name . '_f32';
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidCompressible - compressible flow relations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio);
    my $p0_over_p = isentropic_pressure_ratio( 1.4, 2.0 );

=head1 DESCRIPTION

This module binds the C library of the ricemath-fluid-compressible crate with
L<FFI::Platypus>. Each function returns a number, or throws an error object. The
C<regime> argument is C<0>, C<1>, C<'subsonic'> or C<'supersonic'>.

=head1 FUNCTIONS

=head2 isentropic_temperature_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 isentropic_pressure_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 isentropic_density_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 isentropic_area_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_temperature_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_pressure_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_density_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_velocity_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_total_pressure_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_friction_parameter

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 fanno_mach_from_friction_parameter

Arguments: gamma, value, regime. The C<_f32> twin uses single precision.

=head2 fanno_mach_from_total_pressure_ratio

Arguments: gamma, ratio, regime. The C<_f32> twin uses single precision.

=head2 fanno_mach_from_temperature_ratio

Arguments: gamma, ratio. The C<_f32> twin uses single precision.

=head2 fanno_mach_from_pressure_ratio

Arguments: gamma, ratio. The C<_f32> twin uses single precision.

=head2 isentropic_mach_from_temperature_ratio

Arguments: gamma, ratio. The C<_f32> twin uses single precision.

=head2 isentropic_mach_from_pressure_ratio

Arguments: gamma, ratio. The C<_f32> twin uses single precision.

=head2 isentropic_mach_from_density_ratio

Arguments: gamma, ratio. The C<_f32> twin uses single precision.

=head2 isentropic_mach_from_area_ratio

Arguments: gamma, ratio, regime. The C<_f32> twin uses single precision.

=head2 normal_shock_mach

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 normal_shock_pressure_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 normal_shock_density_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 normal_shock_temperature_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 normal_shock_total_pressure_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 normal_shock_pitot_ratio

Arguments: gamma, mach. The C<_f32> twin uses single precision.

=head2 isentropic_temperature_ratio_f32

Single precision form of C<isentropic_temperature_ratio>.

=head2 isentropic_pressure_ratio_f32

Single precision form of C<isentropic_pressure_ratio>.

=head2 isentropic_density_ratio_f32

Single precision form of C<isentropic_density_ratio>.

=head2 isentropic_area_ratio_f32

Single precision form of C<isentropic_area_ratio>.

=head2 fanno_temperature_ratio_f32

Single precision form of C<fanno_temperature_ratio>.

=head2 fanno_pressure_ratio_f32

Single precision form of C<fanno_pressure_ratio>.

=head2 fanno_density_ratio_f32

Single precision form of C<fanno_density_ratio>.

=head2 fanno_velocity_ratio_f32

Single precision form of C<fanno_velocity_ratio>.

=head2 fanno_total_pressure_ratio_f32

Single precision form of C<fanno_total_pressure_ratio>.

=head2 fanno_friction_parameter_f32

Single precision form of C<fanno_friction_parameter>.

=head2 fanno_mach_from_friction_parameter_f32

Single precision form of C<fanno_mach_from_friction_parameter>.

=head2 fanno_mach_from_total_pressure_ratio_f32

Single precision form of C<fanno_mach_from_total_pressure_ratio>.

=head2 fanno_mach_from_temperature_ratio_f32

Single precision form of C<fanno_mach_from_temperature_ratio>.

=head2 fanno_mach_from_pressure_ratio_f32

Single precision form of C<fanno_mach_from_pressure_ratio>.

=head2 isentropic_mach_from_temperature_ratio_f32

Single precision form of C<isentropic_mach_from_temperature_ratio>.

=head2 isentropic_mach_from_pressure_ratio_f32

Single precision form of C<isentropic_mach_from_pressure_ratio>.

=head2 isentropic_mach_from_density_ratio_f32

Single precision form of C<isentropic_mach_from_density_ratio>.

=head2 isentropic_mach_from_area_ratio_f32

Single precision form of C<isentropic_mach_from_area_ratio>.

=head2 normal_shock_mach_f32

Single precision form of C<normal_shock_mach>.

=head2 normal_shock_pressure_ratio_f32

Single precision form of C<normal_shock_pressure_ratio>.

=head2 normal_shock_density_ratio_f32

Single precision form of C<normal_shock_density_ratio>.

=head2 normal_shock_temperature_ratio_f32

Single precision form of C<normal_shock_temperature_ratio>.

=head2 normal_shock_total_pressure_ratio_f32

Single precision form of C<normal_shock_total_pressure_ratio>.

=head2 normal_shock_pitot_ratio_f32

Single precision form of C<normal_shock_pitot_ratio>.

=head1 ERRORS

A non-zero code of the C library is thrown as an object of a subclass of
L<Math::RiceMath::FluidCompressible::Error> (C<InvalidInput>, C<NoValue>,
C<NoConvergence>, C<NullPointer>, C<Panic>, C<UnknownError>), with the fields
of the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
