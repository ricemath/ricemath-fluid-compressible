package Math::RiceMath::FluidCompressible::X28;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::FluidCompressible::Error;
use Math::RiceMath::FluidCompressible::FFI;
use Math::RiceMath::FluidCompressible ();
our $VERSION = 'v0.1.2';
use Exporter 'import';
our @EXPORT_OK;

# One line for each function: name (the C name adds rm_comp_), the number of results, then the
# argument names. A function with several results gives a list of numbers, in the order of the
# C header (capi/include/ricemath_fluid_compressible_x28.h).
my @TABLE = (
    [ conical_shock_flow_taylor_maccoll           => 3, qw(gamma mach beta) ],
    [ conical_shock_max_cone_angle_taylor_maccoll => 1, qw(gamma mach) ],
    [ conical_shock_wave_angle_taylor_maccoll     => 1, qw(gamma mach theta branch) ],
    [ shock_polar_velocity                        => 2, qw(gamma mach beta) ],
    [ shock_polar_pressure                        => 2, qw(gamma mach beta) ],
    [ oblique_shock_regular_reflection            => 6, qw(gamma mach beta branch) ],
    [ end_wall_reflected_shock_pressure_ratio     => 1, qw(gamma mach) ],
    [ vibrational_gamma                           => 1, qw(gamma theta_v temperature) ],
    [ vibrational_isentropic_mach           => 1, qw(gamma theta_v total_temperature temperature) ],
    [ vibrational_isentropic_pressure_ratio => 1, qw(gamma theta_v total_temperature temperature) ],
    [ vibrational_normal_shock              => 3, qw(gamma theta_v mach temperature) ],
);
my %BRANCH    = ( weak => 0, strong => 1 );
my $FFI_CLASS = 'Math::RiceMath::FluidCompressible::FFI';

sub _raise {
    my ( $rc, $d ) = @_;
    my $thrower = Math::RiceMath::FluidCompressible->can('_throw');
    return $thrower->( $rc, $d );
}

sub _make {
    my ( $name, $count, $args, $float ) = @_;
    my @types    = map { $_ eq 'branch' ? 'sint32' : $float } @{$args};
    my $out_type = $count > 1 ? "$float\[$count]" : "$float*";
    my $c
        = $FFI_CLASS->can('ffi')->()
        ->function( "rm_comp_$name"
            . ( $float eq 'float' ? '_f32' : q{} )                                           =>
            [ @types, $out_type, 'record(Math::RiceMath::FluidCompressible::FFI::Detail)*' ] =>
            'sint32' );
    my $argc = scalar @{$args};
    return sub {
        croak "$name needs $argc arguments" if @_ != $argc;
        my @in  = map { exists $BRANCH{ lc( $_ // q{} ) } ? $BRANCH{ lc $_ } : $_ } @_;
        my $d   = Math::RiceMath::FluidCompressible::FFI::Detail->new;
        my @out = (0) x $count;
        my $one = 0;
        my $rc  = $c->call( @in, ( $count > 1 ? \@out : \$one ), $d );
        _raise( $rc, $d ) if $rc;
        return $count > 1 ? @out : $one;
    };
}
for my $row (@TABLE) {
    my ( $name, $count, @args ) = @{$row};
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs from one table
    *{$name} = _make( $name, $count, \@args, 'double' );
    *{ $name . '_f32' } = _make( $name, $count, \@args, 'float' );
    push @EXPORT_OK, $name, $name . '_f32';
}

# The names of the table, for the tests.
sub table_names {
    return map { $_->[0] } @TABLE;
}
1;
__END__

=head1 NAME

Math::RiceMath::FluidCompressible::X28 - conical shocks, shock polars, reflections and a vibrating gas

=head1 SYNOPSIS

    use Math::RiceMath::FluidCompressible::X28 qw(shock_polar_pressure vibrational_normal_shock);
    my ( $deflection, $p2_p1 ) = shock_polar_pressure( 1.4, 2.5, 0.8 );
    my ( $p, $rho, $t ) = vibrational_normal_shock( 1.4, 3055, 2.5, 800 );

=head1 DESCRIPTION

This module adds the X28 group of the C library. Angles are in radians. Nothing is exported by
default. Each function has an C<_f32> variant that uses single precision. A function with several
results returns a list of numbers. A function with one result returns one number. An invalid input
throws a C<Math::RiceMath::FluidCompressible::Error> object, as the main module does. The
uncertain forms (C<_u> and C<_propagate>) of these functions are not in this language.

=head1 FUNCTIONS

=head2 conical_shock_flow_taylor_maccoll / conical_shock_flow_taylor_maccoll_f32

Call: C<conical_shock_flow_taylor_maccoll($gamma, $mach, $beta)>. Returns a list of 3 numbers: the cone angle, the surface Mach number and the ratio p_cone/p1. C<beta> is the shock wave angle.

    my @cone = conical_shock_flow_taylor_maccoll(1.4, 2.5, 0.8);

=head2 conical_shock_max_cone_angle_taylor_maccoll / conical_shock_max_cone_angle_taylor_maccoll_f32

Call: C<conical_shock_max_cone_angle_taylor_maccoll($gamma, $mach)>. Returns one number: the largest cone angle with an attached shock.

    my $max = conical_shock_max_cone_angle_taylor_maccoll(1.4, 2.5);

=head2 conical_shock_wave_angle_taylor_maccoll / conical_shock_wave_angle_taylor_maccoll_f32

Call: C<conical_shock_wave_angle_taylor_maccoll($gamma, $mach, $theta, $branch)>. Returns one number: the shock wave angle for the cone angle C<theta>. C<branch> is C<weak> or C<strong>.

    my $beta = conical_shock_wave_angle_taylor_maccoll(1.4, 2.5, 0.2, 'strong');

=head2 shock_polar_velocity / shock_polar_velocity_f32

Call: C<shock_polar_velocity($gamma, $mach, $beta)>. Returns a list of 2 numbers: u/V1 and v/V1.

    my ( $u, $v ) = shock_polar_velocity(1.4, 2.5, 0.8);

=head2 shock_polar_pressure / shock_polar_pressure_f32

Call: C<shock_polar_pressure($gamma, $mach, $beta)>. Returns a list of 2 numbers: the deflection and p2/p1.

    my ( $deflection, $ratio ) = shock_polar_pressure(1.4, 2.5, 0.8);

=head2 oblique_shock_regular_reflection / oblique_shock_regular_reflection_f32

Call: C<oblique_shock_regular_reflection($gamma, $mach, $beta, $branch)>. Returns a list of 6 numbers: the deflection, the intermediate Mach number, the reflected wave angle, the wall angle, the downstream Mach number and p3/p1.

    my @state = oblique_shock_regular_reflection(1.4, 2.5, 0.55, 'strong');

=head2 end_wall_reflected_shock_pressure_ratio / end_wall_reflected_shock_pressure_ratio_f32

Call: C<end_wall_reflected_shock_pressure_ratio($gamma, $mach)>. Returns one number: the pressure ratio of the shock after it reflects from a closed end.

    my $ratio = end_wall_reflected_shock_pressure_ratio(1.4, 2.5);

=head2 vibrational_gamma / vibrational_gamma_f32

Call: C<vibrational_gamma($gamma, $theta_v, $temperature)>. Returns one number: the ratio of specific heats of the vibrating gas.

    my $g = vibrational_gamma(1.4, 3055, 800);

=head2 vibrational_isentropic_mach / vibrational_isentropic_mach_f32

Call: C<vibrational_isentropic_mach($gamma, $theta_v, $total_temperature, $temperature)>. Returns one number: the Mach number of the vibrating gas.

    my $m = vibrational_isentropic_mach(1.4, 3055, 2000, 800);

=head2 vibrational_isentropic_pressure_ratio / vibrational_isentropic_pressure_ratio_f32

Call: C<vibrational_isentropic_pressure_ratio($gamma, $theta_v, $total_temperature, $temperature)>. Returns one number: the pressure ratio of the vibrating gas.

    my $p = vibrational_isentropic_pressure_ratio(1.4, 3055, 2000, 800);

=head2 vibrational_normal_shock / vibrational_normal_shock_f32

Call: C<vibrational_normal_shock($gamma, $theta_v, $mach, $temperature)>. Returns a list of 3 numbers: the pressure, density and temperature ratios.

    my ( $p, $rho, $t ) = vibrational_normal_shock(1.4, 3055, 2.5, 800);

=head1 AUTHOR

Kevin J. Rice

=head1 COPYRIGHT AND LICENSE

Same as the main module, L<Math::RiceMath::FluidCompressible>.

=cut
