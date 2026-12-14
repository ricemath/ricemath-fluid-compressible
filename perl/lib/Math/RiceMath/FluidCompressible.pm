package Math::RiceMath::FluidCompressible;
use strict;
use warnings;
use feature 'state';
use Carp qw(croak);
use Math::RiceMath::FluidCompressible::Error;
use Math::RiceMath::FluidCompressible::FFI;
our $VERSION = 'v0.1.1';
use Exporter 'import';
our @EXPORT_OK;

# One line for each function: name (the C name adds rm_comp_), then the argument names.
my @TABLE = (
    [ isentropic_temperature_ratio                => qw(gamma mach) ],
    [ isentropic_pressure_ratio                   => qw(gamma mach) ],
    [ isentropic_density_ratio                    => qw(gamma mach) ],
    [ isentropic_area_ratio                       => qw(gamma mach) ],
    [ fanno_temperature_ratio                     => qw(gamma mach) ],
    [ fanno_pressure_ratio                        => qw(gamma mach) ],
    [ fanno_density_ratio                         => qw(gamma mach) ],
    [ fanno_velocity_ratio                        => qw(gamma mach) ],
    [ fanno_total_pressure_ratio                  => qw(gamma mach) ],
    [ fanno_friction_parameter                    => qw(gamma mach) ],
    [ fanno_mach_from_friction_parameter          => qw(gamma value regime) ],
    [ fanno_mach_from_total_pressure_ratio        => qw(gamma ratio regime) ],
    [ fanno_mach_from_temperature_ratio           => qw(gamma ratio) ],
    [ fanno_mach_from_pressure_ratio              => qw(gamma ratio) ],
    [ isentropic_mach_from_temperature_ratio      => qw(gamma ratio) ],
    [ isentropic_mach_from_pressure_ratio         => qw(gamma ratio) ],
    [ isentropic_mach_from_density_ratio          => qw(gamma ratio) ],
    [ isentropic_mach_from_area_ratio             => qw(gamma ratio regime) ],
    [ normal_shock_mach                           => qw(gamma mach) ],
    [ normal_shock_pressure_ratio                 => qw(gamma mach) ],
    [ normal_shock_density_ratio                  => qw(gamma mach) ],
    [ normal_shock_temperature_ratio              => qw(gamma mach) ],
    [ normal_shock_total_pressure_ratio           => qw(gamma mach) ],
    [ normal_shock_pitot_ratio                    => qw(gamma mach) ],
    [ normal_shock_mach_from_pressure_ratio       => qw(gamma ratio) ],
    [ normal_shock_mach_from_density_ratio        => qw(gamma ratio) ],
    [ normal_shock_mach_from_temperature_ratio    => qw(gamma ratio) ],
    [ normal_shock_mach_from_downstream_mach      => qw(gamma mach2) ],
    [ normal_shock_mach_from_total_pressure_ratio => qw(gamma ratio) ],
    [ oblique_shock_deflection                    => qw(gamma mach beta) ],
    [ oblique_shock_downstream_mach               => qw(gamma mach beta) ],
    [ oblique_shock_max_deflection                => qw(gamma mach) ],
    [ oblique_shock_max_deflection_wave_angle     => qw(gamma mach) ],
    [ oblique_shock_sonic_wave_angle              => qw(gamma mach) ],
    [ oblique_shock_sonic_deflection              => qw(gamma mach) ],
    [ oblique_shock_wave_angle                    => qw(gamma mach theta branch) ],
    [ prandtl_meyer_angle                         => qw(gamma mach) ],
    [ prandtl_meyer_max_angle                     => qw(gamma) ],
    [ prandtl_meyer_mach                          => qw(gamma nu) ],
    [ expansion_fan_mach                          => qw(gamma mach turn) ],
    [ mach_angle                                  => qw(mach) ],
    [ rayleigh_pressure_ratio                     => qw(gamma mach) ],
    [ rayleigh_temperature_ratio                  => qw(gamma mach) ],
    [ rayleigh_density_ratio                      => qw(gamma mach) ],
    [ rayleigh_velocity_ratio                     => qw(gamma mach) ],
    [ rayleigh_total_temperature_ratio            => qw(gamma mach) ],
    [ rayleigh_total_pressure_ratio               => qw(gamma mach) ],
    [ rayleigh_mach_from_total_temperature_ratio  => qw(gamma ratio regime) ],
    [ rayleigh_mach_from_total_pressure_ratio     => qw(gamma ratio regime) ],
    [ rayleigh_mach_from_pressure_ratio           => qw(gamma ratio) ],
);
my %REGIME    = ( subsonic => 0, supersonic => 1, weak => 0, strong => 1 );
my $FFI_CLASS = 'Math::RiceMath::FluidCompressible::FFI';

sub _throw {
    my ( $code, $d ) = @_;
    my $kind = $code & 255;
    state $kind_name
        = $FFI_CLASS->can('ffi')->()->function( rm_comp_error_kind_name => ['sint32'] => 'string' );
    my $class = $Math::RiceMath::FluidCompressible::Error::KIND_CLASS{$kind}
        || 'Math::RiceMath::FluidCompressible::Error::UnknownError';
    my $flags = $d->set;
    my %num;
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $num{$name} = $d->$name if $flags & $bit;
        $bit <<= 1;
    }
    return $class->throw(
        status    => $code,
        kind      => $kind,
        kind_name => $kind_name->call($code),
        field     => ( split /\0/msx, $d->field )[0]  // q{},
        reason    => ( split /\0/msx, $d->reason )[0] // q{},
        position  => ( $code >> 8 ) - 1,
        %num
    );
}

sub _make {
    my ( $name, $args, $float ) = @_;
    my @types = map { ( $_ eq 'regime' || $_ eq 'branch' ) ? 'sint32' : $float } @{$args};
    my $c
        = $FFI_CLASS->can('ffi')->()
        ->function( "rm_comp_$name"
            . ( $float eq 'float' ? '_f32' : q{} )                                           =>
            [ @types, "$float*", 'record(Math::RiceMath::FluidCompressible::FFI::Detail)*' ] =>
            'sint32' );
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
C<regime> argument is C<0>, C<1>, C<'subsonic'> or C<'supersonic'>. The C<branch> argument is C<0>, C<1>, C<'weak'> or C<'strong'>.

=head1 FUNCTIONS

The two names on each line take the arguments in parentheses, in order.

    isentropic_temperature_ratio, isentropic_temperature_ratio_f32 (gamma, mach)
    isentropic_pressure_ratio, isentropic_pressure_ratio_f32 (gamma, mach)
    isentropic_density_ratio, isentropic_density_ratio_f32 (gamma, mach)
    isentropic_area_ratio, isentropic_area_ratio_f32 (gamma, mach)
    fanno_temperature_ratio, fanno_temperature_ratio_f32 (gamma, mach)
    fanno_pressure_ratio, fanno_pressure_ratio_f32 (gamma, mach)
    fanno_density_ratio, fanno_density_ratio_f32 (gamma, mach)
    fanno_velocity_ratio, fanno_velocity_ratio_f32 (gamma, mach)
    fanno_total_pressure_ratio, fanno_total_pressure_ratio_f32 (gamma, mach)
    fanno_friction_parameter, fanno_friction_parameter_f32 (gamma, mach)
    fanno_mach_from_friction_parameter, fanno_mach_from_friction_parameter_f32 (gamma, value, regime)
    fanno_mach_from_total_pressure_ratio, fanno_mach_from_total_pressure_ratio_f32 (gamma, ratio, regime)
    fanno_mach_from_temperature_ratio, fanno_mach_from_temperature_ratio_f32 (gamma, ratio)
    fanno_mach_from_pressure_ratio, fanno_mach_from_pressure_ratio_f32 (gamma, ratio)
    isentropic_mach_from_temperature_ratio, isentropic_mach_from_temperature_ratio_f32 (gamma, ratio)
    isentropic_mach_from_pressure_ratio, isentropic_mach_from_pressure_ratio_f32 (gamma, ratio)
    isentropic_mach_from_density_ratio, isentropic_mach_from_density_ratio_f32 (gamma, ratio)
    isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio_f32 (gamma, ratio, regime)
    normal_shock_mach, normal_shock_mach_f32 (gamma, mach)
    normal_shock_pressure_ratio, normal_shock_pressure_ratio_f32 (gamma, mach)
    normal_shock_density_ratio, normal_shock_density_ratio_f32 (gamma, mach)
    normal_shock_temperature_ratio, normal_shock_temperature_ratio_f32 (gamma, mach)
    normal_shock_total_pressure_ratio, normal_shock_total_pressure_ratio_f32 (gamma, mach)
    normal_shock_pitot_ratio, normal_shock_pitot_ratio_f32 (gamma, mach)
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_pressure_ratio_f32 (gamma, ratio)
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_density_ratio_f32 (gamma, ratio)
    normal_shock_mach_from_temperature_ratio, normal_shock_mach_from_temperature_ratio_f32 (gamma, ratio)
    normal_shock_mach_from_downstream_mach, normal_shock_mach_from_downstream_mach_f32 (gamma, mach2)
    normal_shock_mach_from_total_pressure_ratio, normal_shock_mach_from_total_pressure_ratio_f32 (gamma, ratio)
    oblique_shock_deflection, oblique_shock_deflection_f32 (gamma, mach, beta)
    oblique_shock_downstream_mach, oblique_shock_downstream_mach_f32 (gamma, mach, beta)
    oblique_shock_max_deflection, oblique_shock_max_deflection_f32 (gamma, mach)
    oblique_shock_max_deflection_wave_angle, oblique_shock_max_deflection_wave_angle_f32 (gamma, mach)
    oblique_shock_sonic_wave_angle, oblique_shock_sonic_wave_angle_f32 (gamma, mach)
    oblique_shock_sonic_deflection, oblique_shock_sonic_deflection_f32 (gamma, mach)
    oblique_shock_wave_angle, oblique_shock_wave_angle_f32 (gamma, mach, theta, branch)
    prandtl_meyer_angle, prandtl_meyer_angle_f32 (gamma, mach)
    prandtl_meyer_max_angle, prandtl_meyer_max_angle_f32 (gamma)
    prandtl_meyer_mach, prandtl_meyer_mach_f32 (gamma, nu)
    expansion_fan_mach, expansion_fan_mach_f32 (gamma, mach, turn)
    mach_angle, mach_angle_f32 (mach)
    rayleigh_pressure_ratio, rayleigh_pressure_ratio_f32 (gamma, mach)
    rayleigh_temperature_ratio, rayleigh_temperature_ratio_f32 (gamma, mach)
    rayleigh_density_ratio, rayleigh_density_ratio_f32 (gamma, mach)
    rayleigh_velocity_ratio, rayleigh_velocity_ratio_f32 (gamma, mach)
    rayleigh_total_temperature_ratio, rayleigh_total_temperature_ratio_f32 (gamma, mach)
    rayleigh_total_pressure_ratio, rayleigh_total_pressure_ratio_f32 (gamma, mach)
    rayleigh_mach_from_total_temperature_ratio, rayleigh_mach_from_total_temperature_ratio_f32 (gamma, ratio, regime)
    rayleigh_mach_from_total_pressure_ratio, rayleigh_mach_from_total_pressure_ratio_f32 (gamma, ratio, regime)
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_pressure_ratio_f32 (gamma, ratio)

The C<_f32> twin uses single precision.

=head1 ERRORS

A non-zero code of the C library is thrown as an object of a subclass of
L<Math::RiceMath::FluidCompressible::Error> (C<InvalidInput>, C<NoValue>,
C<NoConvergence>, C<NullPointer>, C<Panic>, C<UnknownError>), with the fields
of the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
