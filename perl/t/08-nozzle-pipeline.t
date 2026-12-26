package main;    ## no critic (Modules::ProhibitExcessMainComplexity) -- one test file replays every row set of the folder
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/lib";
use NativeLib ();
if ( defined( my $why = NativeLib::skip_reason() ) ) { plan skip_all => $why }
my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
plan skip_all => 'repository checkout required' if !-e File::Spec->catfile( $root, '.git' );
require Math::RiceMath::FluidCompressible::NozzlePipeline;
require Math::RiceMath::FluidCompressible::PipeFlow;
require Math::RiceMath::FluidCompressible::X28;
require Math::RiceMath::FluidCompressible;
my $package = 'Math::RiceMath::FluidCompressible::NozzlePipeline';

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    chomp @lines;
    return @lines;
}

sub near {
    my ( $got, $want, $tol, $what ) = @_;
    return ok( abs( $got - $want ) <= $tol * abs $want, "$what: got $got, want $want" );
}
sub call_fn { my ( $name, @args ) = @_; return $package->can($name)->(@args) }

# Given the two C headers, when the names of their functions are listed, then every name is a
# function of a module of this folder (the coverage test of this row).
my @mods = map {"Math::RiceMath::FluidCompressible::$_"} qw(NozzlePipeline PipeFlow X28);
push @mods, 'Math::RiceMath::FluidCompressible';
my @missing;
for my $h (qw(nozzle_pipeline pipe_flow)) {
    my $file = File::Spec->catfile( $root, 'capi', 'include', "ricemath_fluid_compressible_$h.h" );
    for my $line ( read_lines($file) ) {
        my ( $name, $f32 ) = $line =~ /\Aint32_t\s+rm_comp_(\w+?)(_f32)?\(/msx or next;
        my $want = $name . ( $f32 // q{} );
        push @missing, $want if !grep { $_->can($want) } @mods;
    }
}
is( \@missing, [], 'every function of the two headers is in a module of this folder' );
is( scalar( () = $package->table_names ), 29, '29 functions in the nozzle and pipeline module' );

# The reference rows are read in place from tests/data/nozzle_reference.tsv.
my %rows;
for my $line ( read_lines( File::Spec->catfile( $root, 'tests', 'data', 'nozzle_reference.tsv' ) ) )
{
    next if $line =~ /\A\#/msx;
    my ( $kind, @v ) = split /\t/msx, $line;
    push @{ $rows{$kind} }, \@v;
}
for my $r ( @{ $rows{critical} } ) {
    near( call_fn( nozzle_critical_pressure_ratio => $r->[0] ), $r->[1], 1e-11, 'critical' );
}
for my $r ( @{ $rows{choked_param} } ) {
    near( call_fn( nozzle_choked_flow_parameter => $r->[0] ), $r->[1], 1e-11, 'choked_param' );
}
for my $r ( @{ $rows{param} } ) {
    near( call_fn( nozzle_mass_flow_parameter => $r->[1], $r->[0] ), $r->[2], 1e-11, 'param' );
}
for my $r ( @{ $rows{ratios} } ) {
    my $tol = $r->[1] < 1.01 ? 1e-8 : 1e-11;
    my @got = call_fn( nozzle_pressure_ratios => $r->[1], $r->[0] );
    near( $got[$_], $r->[ 2 + $_ ], $tol, "ratios $_" ) for 0 .. 2;
}
for my $r ( @{ $rows{cf} } ) {
    my $tol = $r->[1] < 1.01 ? 1e-8 : 1e-11;
    near( call_fn( nozzle_thrust_coefficient => $r->[1], $r->[2], $r->[0] ), $r->[3], $tol, 'cf' );
}
for my $r ( @{ $rows{regime} } ) {
    is( call_fn( nozzle_regime => $r->[1], $r->[2], $r->[0] ), int( $r->[3] + 0.5 ), 'regime' );
}
for my $r ( @{ $rows{shock} } ) {
    my $tol = $r->[1] < 1.01 ? 1e-7 : 1e-10;
    my @got = call_fn( nozzle_shock_location => $r->[1], $r->[2], $r->[0] );
    near( $got[$_], $r->[ 3 + $_ ], $tol, "shock $_" ) for 0 .. 3;
}
for my $r ( @{ $rows{choked_mdot} } ) {
    near( call_fn( nozzle_choked_mass_flow          => @{$r}[ 0 .. 4 ] ), $r->[5], 1e-11, 'mdot' );
    near( call_fn( nozzle_throat_area_for_mass_flow => $r->[5], @{$r}[ 1 .. 4 ] ),
        $r->[0], 1e-11, 'area' );
}
for my $r ( @{ $rows{discharge} } ) {
    my ( $m, $choked ) = call_fn( nozzle_discharge_mass_flow => @{$r}[ 0 .. 6 ] );
    near( $m, $r->[7], 1e-11, 'discharge' );
    is( $choked, int( $r->[8] + 0.5 ), 'discharge choked flag' );
}
for my $r ( @{ $rows{cstar} } ) {
    near( call_fn( nozzle_characteristic_velocity => @{$r}[ 0 .. 2 ] ), $r->[3], 1e-11, 'c*' );
}
for my $r ( @{ $rows{isp} } ) {
    near( call_fn( nozzle_specific_impulse => $r->[0], $r->[1] ), $r->[2], 1e-11, 'isp' );
}
near( call_fn( nozzle_thrust => 0.001, 1e6, 1.5 ), 1500, 1e-15, 'thrust' );
near(
    call_fn( nozzle_mass_flow => 0.001, 1, 1e6, 300, 1.4, 287.05 ),
    call_fn( nozzle_choked_mass_flow => 0.001, 1e6, 300, 1.4, 287.05 ),
    1e-11, 'mass flow at Mach 1'
);

# Compression: the constants of tests/pipeline/refs_compression.rs, with the calls of tests/compression.rs.
my %c;
for my $line (
    read_lines( File::Spec->catfile( $root, 'tests', 'pipeline', 'refs_compression.rs' ) ) )
{
    if ( $line =~ /const\s+(\w+):\s*f64\s*=\s*([\d_.]+)\s*;/msx ) {
        my ( $key, $v ) = ( $1, $2 );
        $v =~ s/_//gmsx;
        $c{$key} = $v;
    }
}
is( scalar keys %c, 6, 'six compression constants' );
near( call_fn( isothermal_work_compression => 1e5, 1e6, 300, 1 ), $c{ISO_WORK}, 1e-13, 'iso work' );
near( call_fn( isentropic_work_compression => 300, 1.4, 1e5, 1e6, 1, 0.78 ),
    $c{ISEN_WORK}, 1e-13, 'isentropic work' );
near( call_fn( isentropic_t_rise_compression => 286.8, 54050, 432_400, 1.4, 1 ),
    $c{T_RISE_ETA1}, 1e-13, 't rise eta 1' );
near( call_fn( isentropic_t_rise_compression => 286.8, 54050, 432_400, 1.4, 0.78 ),
    $c{T_RISE_ETA078}, 1e-13, 't rise eta 0.78' );
my $n = call_fn( polytropic_exponent => 1.4, 0.78 );
near( $n, $c{POLY_EXP}, 1e-13, 'polytropic exponent' );
near( call_fn( polytropic_efficiency_from_exponent => 1.4, $n ), 0.78, 1e-13, 'eta_p from n' );
my $s = call_fn( isentropic_efficiency_from_polytropic => 10, 1.4, 0.78 );
near( $s,                                                              $c{ETA_S}, 1e-13, 'eta_s' );
near( call_fn( polytropic_efficiency_from_isentropic => 10, 1.4, $s ), 0.78, 1e-12, 'eta_p back' );
is( call_fn( compression_power => 5000, 3 ), 15000, 'compression_power' );
near( call_fn( compression_power_mass => 5000, 0.016, 2 ),
    625_000, 1e-15, 'compression_power_mass' );

# Pipeline: the 60 cases of tests/pipeline/refs.rs.
my @cases;
my $in_cases;
for my $line ( read_lines( File::Spec->catfile( $root, 'tests', 'pipeline', 'refs.rs' ) ) ) {
    if    ( $line =~ /const\s+CASES:/msx ) { $in_cases = 1; next }
    elsif ( $line =~ /\A\];/msx )          { $in_cases = 0; next }
    next if !$in_cases;
    if ( $line =~ /\A\s*\[(.*)\],\s*\z/msx ) {
        ( my $list = $1 ) =~ s/_//gmsx;
        push @cases, [ split /\s*,\s*/msx, $list ];
    }
}
is( scalar @cases, 60, 'sixty pipeline cases' );
for my $row (@cases) {
    my ( $f, @v ) = @{$row};
    my $q = pop @v;
    my %in;
    @in{qw(sg t_avg length diameter p1 p2 z_avg efficiency viscosity)} = @v;
    @in{qw(t_std p_std)}                                               = ( 288.7, 101_325 );
    $f                                                                 = int( $f + 0.5 );
    near( call_fn( pipeline_flow => $f, \%in ), $q, 1e-12, "pipeline_flow $f" );
    near( call_fn( pipeline_inlet_pressure  => $f, \%in, $q ), $in{p1},       1e-10, 'inlet' );
    near( call_fn( pipeline_outlet_pressure => $f, \%in, $q ), $in{p2},       1e-10, 'outlet' );
    near( call_fn( pipeline_length          => $f, \%in, $q ), $in{length},   1e-10, 'length' );
    near( call_fn( pipeline_diameter        => $f, \%in, $q ), $in{diameter}, 1e-10, 'diameter' );
    my @all = call_fn( pipeline_flow_all => \%in );
    is( scalar @all, 8, 'pipeline_flow_all gives 8 flows' );
    near( $all[$f], $q, 1e-12, 'pipeline_flow_all entry' );
}

# One invalid input for each function: NaN in the first number, or a bad record.
my $ok_in = {
    sg         => 0.7,
    t_avg      => 280,
    length     => 1e5,
    diameter   => 0.3,
    p1         => 9e6,
    p2         => 2e6,
    z_avg      => 0.9,
    efficiency => 1,
    viscosity  => 1e-5,
    t_std      => 288.15,
    p_std      => 101_325
};
my $nan = 9**9**9 / 9**9**9;
for my $row ( @{ [ $package->table_names ] } ) {
    my $name = $row;
    my @args;
    if    ( $name =~ /\Apipeline_flow_all\z/msx ) { @args = ( { %{$ok_in}, sg => 0 } ) }
    elsif ( $name =~ /\Apipeline_flow\z/msx )     { @args = ( 0, { %{$ok_in}, sg => 0 } ) }
    elsif ( $name =~ /\Apipeline_/msx )           { @args = ( 0, { %{$ok_in}, sg => 0 }, 100 ) }
    else {
        my $good = {
            nozzle_mass_flow_parameter            => [ 0.5, 1.4 ],
            nozzle_choked_flow_parameter          => [1.4],
            nozzle_mass_flow                      => [ 0.001, 1,   1e6, 300, 1.4, 287 ],
            nozzle_choked_mass_flow               => [ 0.001, 1e6, 300, 1.4, 287 ],
            nozzle_throat_area_for_mass_flow      => [ 1,     1e6, 300, 1.4, 287 ],
            nozzle_critical_pressure_ratio        => [1.4],
            nozzle_thrust_coefficient             => [ 2,     0.1, 1.4 ],
            nozzle_thrust                         => [ 0.001, 1e6, 1.5 ],
            nozzle_characteristic_velocity        => [ 3000,  1.2, 400 ],
            nozzle_specific_impulse               => [ 1.5,   1700 ],
            nozzle_discharge_mass_flow            => [ 0.001, 1e6, 300, 8e5, 1.4, 287, 0.9 ],
            nozzle_pressure_ratios                => [ 2,     1.4 ],
            nozzle_shock_location                 => [ 2,     0.6,   1.4 ],
            isothermal_work_compression           => [ 1e5,   1e6,   300,     1 ],
            isentropic_work_compression           => [ 300,   1.4,   1e5,     1e6, 1, 0.78 ],
            isentropic_t_rise_compression         => [ 286.8, 54050, 432_400, 1.4, 1 ],
            polytropic_exponent                   => [ 1.4,   0.78 ],
            polytropic_efficiency_from_exponent   => [ 1.4,   1.5 ],
            isentropic_efficiency_from_polytropic => [ 10,    1.4, 0.78 ],
            polytropic_efficiency_from_isentropic => [ 10,    1.4, 0.7 ],
            compression_power                     => [ 5000,  3 ],
            compression_power_mass                => [ 5000,  0.016, 2 ],
            nozzle_regime                         => [ 2,     0.6,   1.4 ],
        }->{$name};
        @args = @{$good};
        $args[0] = $nan;
    }
    my $err = dies { call_fn( $name, @args ) };
    isa_ok( $err, ['Math::RiceMath::FluidCompressible::Error'], "$name rejects an invalid input" );
}
done_testing;
1;
