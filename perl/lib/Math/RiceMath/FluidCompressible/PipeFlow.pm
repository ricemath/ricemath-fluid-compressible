package Math::RiceMath::FluidCompressible::PipeFlow;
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
# C header (capi/include/ricemath_fluid_compressible_pipe_flow.h).
my @TABLE = (
    [ isothermal_choke_pressure_ratio => 1, qw(loss) ],
    [ isothermal_mass_flux            => 3,
        qw(p1 p2 temperature gas_constant friction_factor length diameter) ],
    [ isothermal_outlet_pressure => 1,
        qw(p1 mass_flux temperature gas_constant friction_factor length diameter) ],
    [ isothermal_inlet_pressure => 1,
        qw(p2 mass_flux temperature gas_constant friction_factor length diameter) ],
    [ adiabatic_mass_flux            => 6, qw(gamma p1 t1 p2 gas_constant loss) ],
    [ volumetric_flow_at_reference   => 1,
        qw(mass_flow gas_constant reference_pressure reference_temperature) ],
);
my $FFI_CLASS = 'Math::RiceMath::FluidCompressible::FFI';
sub _raise {
    my ( $rc, $d ) = @_;
    my $thrower = Math::RiceMath::FluidCompressible->can('_throw');
    return $thrower->( $rc, $d );
}

sub _make {
    my ( $name, $count, $args, $float ) = @_;
    my @types    = map { $float } @{$args};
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
        my @in  = @_;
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

Math::RiceMath::FluidCompressible::PipeFlow - gas flow in a long pipe with friction

=head1 SYNOPSIS

    use Math::RiceMath::FluidCompressible::PipeFlow qw(isothermal_mass_flux volumetric_flow_at_reference);
    my ( $flux, $p_out, $choked ) = isothermal_mass_flux( 5e5, 4.5e5, 300, 287.05, 0.02, 100, 0.05 );
    my $q = volumetric_flow_at_reference( 2, 287.05, 101325, 273.15 );

=head1 DESCRIPTION

This module adds the pipe flow group of the C library. Units are SI: Pa, K, J/(kg K), m, kg/s and
kg/(m^2 s). The friction factor is the Darcy factor, and C<loss> is f L / D. Nothing is exported by
default. Each function has an C<_f32> variant that uses single precision. A function with several
results returns a list of numbers. A function with one result returns one number. An invalid input
throws a C<Math::RiceMath::FluidCompressible::Error> object, as the main module does. The C library
has no uncertain form of these functions.

=head1 FUNCTIONS

=head2 isothermal_choke_pressure_ratio / isothermal_choke_pressure_ratio_f32

Call: C<isothermal_choke_pressure_ratio($loss)>. Returns one number: the ratio p1 / p2* of the inlet pressure to the choke pressure of the isothermal flow.

    my $ratio = isothermal_choke_pressure_ratio(40);

=head2 isothermal_mass_flux / isothermal_mass_flux_f32

Call: C<isothermal_mass_flux($p1, $p2, $temperature, $gas_constant, $friction_factor, $length, $diameter)>. Returns a list of 3 numbers: the mass flux, the outlet pressure and C<choked> (0 or 1).

    my ( $flux, $p_out, $choked ) = isothermal_mass_flux(5e5, 4.5e5, 300, 287.05, 0.02, 100, 0.05);

=head2 isothermal_outlet_pressure / isothermal_outlet_pressure_f32

Call: C<isothermal_outlet_pressure($p1, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)>. Returns one number: the outlet pressure.

    my $p2 = isothermal_outlet_pressure(5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);

=head2 isothermal_inlet_pressure / isothermal_inlet_pressure_f32

Call: C<isothermal_inlet_pressure($p2, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)>. Returns one number: the inlet pressure.

    my $p1 = isothermal_inlet_pressure(4.5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);

=head2 adiabatic_mass_flux / adiabatic_mass_flux_f32

Call: C<adiabatic_mass_flux($gamma, $p1, $t1, $p2, $gas_constant, $loss)>. Returns a list of 6 numbers: the mass flux, Mach 1, Mach 2, the outlet temperature, the outlet pressure and C<choked> (0 or 1).

    my @flow = adiabatic_mass_flux(1.4, 3e5, 300, 2.5e5, 287.05, 5);

=head2 volumetric_flow_at_reference / volumetric_flow_at_reference_f32

Call: C<volumetric_flow_at_reference($mass_flow, $gas_constant, $reference_pressure, $reference_temperature)>. Returns one number: the volume flow in m^3/s at the reference state.

    my $q = volumetric_flow_at_reference(2, 287.05, 101325, 273.15);

=head1 AUTHOR

Kevin J. Rice

=head1 COPYRIGHT AND LICENSE

Same as the main module, L<Math::RiceMath::FluidCompressible>.

=cut
