package Math::RiceMath::FluidCompressible::NozzlePipeline;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::FluidCompressible::Error;
use Math::RiceMath::FluidCompressible::FFI;
use Math::RiceMath::FluidCompressible ();
our $VERSION = 'v0.1.2';
use Exporter 'import';
our @EXPORT_OK;

# Layouts of rm_comp_pipeline_input and rm_comp_pipeline_input_f32 (field order of the C header).
my @FIELDS = qw(sg t_avg length diameter p1 p2 z_avg efficiency viscosity t_std p_std);
{

    package Math::RiceMath::FluidCompressible::NozzlePipeline::Input;    ## no critic (Modules::ProhibitMultiplePackages) -- internal ABI record stays with its loader
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @FIELDS );

    package Math::RiceMath::FluidCompressible::NozzlePipeline::InputF32;    ## no critic (Modules::ProhibitMultiplePackages) -- internal ABI record stays with its loader
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @FIELDS );
}

# One line for each function: name (the C name adds rm_comp_), the number of results, then the
# argument names. The argument "formula" is a formula code, "input" is the pipeline record (a hash
# reference with the field names of the C struct). Source: capi/include/ricemath_fluid_compressible_nozzle_pipeline.h.
my @TABLE = (
    [ nozzle_mass_flow_parameter       => 1, qw(mach k) ],
    [ nozzle_choked_flow_parameter     => 1, qw(k) ],
    [ nozzle_mass_flow                 => 1, qw(area mach p0 t0 k r) ],
    [ nozzle_choked_mass_flow          => 1, qw(throat_area p0 t0 k r) ],
    [ nozzle_throat_area_for_mass_flow => 1, qw(mdot p0 t0 k r) ],
    [ nozzle_critical_pressure_ratio   => 1, qw(k) ],
    [ nozzle_thrust_coefficient        => 1, qw(area_ratio ambient_pressure_ratio k) ],
    [ nozzle_thrust                    => 1, qw(throat_area p0 coefficient) ],
    [ nozzle_characteristic_velocity   => 1, qw(t0 k r) ],
    [ nozzle_specific_impulse          => 1, qw(thrust_coefficient characteristic_velocity) ],
    [ nozzle_discharge_mass_flow    => 2, qw(area p0 t0 back_pressure k r discharge_coefficient) ],
    [ nozzle_pressure_ratios        => 3, qw(area_ratio k) ],
    [ nozzle_shock_location         => 4, qw(area_ratio back_pressure_ratio k) ],
    [ isothermal_work_compression   => 1, qw(p1 p2 t z) ],
    [ isentropic_work_compression   => 1, qw(t1 k p1 p2 z eta) ],
    [ isentropic_t_rise_compression => 1, qw(t1 p1 p2 k eta) ],
    [ polytropic_exponent           => 1, qw(k eta_p) ],
    [ polytropic_efficiency_from_exponent   => 1, qw(k n) ],
    [ isentropic_efficiency_from_polytropic => 1, qw(pressure_ratio k eta_p) ],
    [ polytropic_efficiency_from_isentropic => 1, qw(pressure_ratio k eta_s) ],
    [ compression_power                     => 1, qw(work_per_mol molar_flow) ],
    [ compression_power_mass                => 1, qw(work_per_mol molar_mass mass_flow) ],
    [ nozzle_regime                         => 1, qw(area_ratio back_pressure_ratio k), 'int' ],
    [ pipeline_flow                         => 1, qw(formula input) ],
    [ pipeline_flow_all                     => 8, qw(input) ],
    [ pipeline_inlet_pressure               => 1, qw(formula input q) ],
    [ pipeline_outlet_pressure              => 1, qw(formula input q) ],
    [ pipeline_length                       => 1, qw(formula input q) ],
    [ pipeline_diameter                     => 1, qw(formula input q) ],
);
my $FFI_CLASS = 'Math::RiceMath::FluidCompressible::FFI';

sub _raise {
    my ( $rc, $d ) = @_;
    my $thrower = Math::RiceMath::FluidCompressible->can('_throw');
    return $thrower->( $rc, $d );
}

sub _record {
    my ( $in, $float, $name ) = @_;
    croak "$name needs a hash reference as input" if ref $in ne 'HASH';
    my $class = 'Math::RiceMath::FluidCompressible::NozzlePipeline::'
        . ( $float eq 'float' ? 'InputF32' : 'Input' );
    my %fields;
    for my $f (@FIELDS) {
        croak "$name: input field $f is missing" if !defined $in->{$f};
        $fields{$f} = $in->{$f};
    }
    return $class->new(%fields);
}

sub _make {
    my ( $name, $count, $args, $float ) = @_;
    my $int    = $args->[-1] eq 'int';
    my @names  = $int              ? @{$args}[ 0 .. $#{$args} - 1 ] : @{$args};
    my $suffix = $float eq 'float' ? '_f32'                         : q{};
    my $rec    = 'record(Math::RiceMath::FluidCompressible::NozzlePipeline::'
        . ( $float eq 'float' ? 'InputF32' : 'Input' ) . ')*';
    my @types    = map { $_ eq 'formula' ? 'sint32' : $_ eq 'input' ? $rec : $float } @names;
    my $out_type = $int ? 'sint32*' : $count > 1 ? "$float\[$count]" : "$float*";
    my $c
        = $FFI_CLASS->can('ffi')->()
        ->function( "rm_comp_$name$suffix" =>
            [ @types, $out_type, 'record(Math::RiceMath::FluidCompressible::FFI::Detail)*' ] =>
            'sint32' );
    my $argc = scalar @names;
    return sub {
        croak "$name needs $argc arguments" if @_ != $argc;
        my @in = @_;
        for my $i ( 0 .. $#names ) {
            $in[$i] = _record( $in[$i], $float, $name ) if $names[$i] eq 'input';
        }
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

Math::RiceMath::FluidCompressible::NozzlePipeline - nozzle flow, compressor work and gas pipeline formulas

=head1 SYNOPSIS

    use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_choked_mass_flow);
    my $mdot = nozzle_choked_mass_flow( 0.001, 1e6, 300, 1.4, 287.05 );

=head1 DESCRIPTION

This module adds the nozzle, compressor and pipeline group of the C library. Units are SI. Nothing is
exported by default. Each function has an C<_f32> variant that uses single precision. A function with
several results returns a list of numbers. An invalid input throws a
C<Math::RiceMath::FluidCompressible::Error> object. A pipeline function takes a formula code
(0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT)
and a hash reference with the keys sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity,
t_std and p_std. The functions are listed in docs/perl.md.

=cut
