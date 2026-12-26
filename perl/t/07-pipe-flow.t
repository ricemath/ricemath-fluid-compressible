package main;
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
require Math::RiceMath::FluidCompressible::PipeFlow;
my $package = 'Math::RiceMath::FluidCompressible::PipeFlow';

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    chomp @lines;
    return @lines;
}

# The reference rows are read in place from tests/pipe_flow/refs.rs (made by tools/oracle).
my %rows;
my $tag;
for my $line ( read_lines( File::Spec->catfile( $root, 'tests', 'pipe_flow', 'refs.rs' ) ) ) {
    if    ( $line =~ /const\s+(ISO|ADI):/msx ) { $tag = $1;  next }
    elsif ( $line =~ /\A\];/msx )              { undef $tag; next }
    next if !defined $tag;
    if ( $line =~ /\A\s*\[(.*)\],\s*\z/msx ) {
        ( my $list = $1 ) =~ s/_//gmsx;
        push @{ $rows{$tag} }, [ split /\s*,\s*/msx, $list ];
    }
}
is( scalar @{ $rows{ISO} }, 5, 'five isothermal rows' );
is( scalar @{ $rows{ADI} }, 6, 'six adiabatic rows' );

sub near {
    my ( $got, $want, $tol, $what ) = @_;
    return ok( abs( $got - $want ) <= $tol * abs $want, "$what: got $got, want $want" );
}
sub call_fn { my ( $name, @args ) = @_; return $package->can($name)->(@args) }

# Given the reference rows, when each function runs, then the result is inside the tolerance of
# tests/pipe_flow.rs.
for my $row ( @{ $rows{ISO} } ) {
    my ( $p1, $g, $t, $r, $f, $l, $d, $p2 ) = @{$row};
    my ( $flux, $out, $choked ) = call_fn( isothermal_mass_flux => $p1, $p2, $t, $r, $f, $l, $d );
    is( $choked, 0, 'isothermal flow is not choked' );
    near( $flux, $g, 1e-9, 'isothermal_mass_flux' );
    near( call_fn( isothermal_outlet_pressure => $p1, $g, $t, $r, $f, $l, $d ),
        $p2, 1e-9, 'isothermal_outlet_pressure' );
    near( call_fn( isothermal_inlet_pressure => $p2, $g, $t, $r, $f, $l, $d ),
        $p1, 1e-9, 'isothermal_inlet_pressure' );
}
my $ratio = call_fn( isothermal_choke_pressure_ratio => 0.02 * 100 / 0.05 );
is( call_fn( isothermal_choke_pressure_ratio => 0 ), 1, 'no loss gives ratio 1' );
near( $ratio**2 - 1 - 2 * log $ratio, 40, 1e-9, 'the choke ratio solves its equation' );
my @choked = call_fn( isothermal_mass_flux => 5e5, 1e3, 300, 287.05, 0.02, 100, 0.05 );
is( $choked[2], 1, 'a low outlet pressure chokes the flow' );
near( $choked[1], 5e5 / $ratio, 1e-9, 'choked outlet pressure' );
my ( $r, $t1, $p1 ) = ( 287.05, 300, 3e5 );

for my $row ( @{ $rows{ADI} } ) {
    my ( $gamma, $m1, $n, $m2, $pr, $tr ) = @{$row};
    my @flow = call_fn( adiabatic_mass_flux => $gamma, $p1, $t1, $p1 * $pr, $r, $n );
    is( scalar @flow, 6, 'adiabatic_mass_flux gives 6 numbers' );
    is( $flow[5],     0, 'adiabatic flow is not choked' );
    near( $flow[1], $m1,       1e-8, 'adiabatic Mach 1' );
    near( $flow[2], $m2,       1e-8, 'adiabatic Mach 2' );
    near( $flow[3], $t1 * $tr, 1e-9, 'adiabatic outlet temperature' );
    near( $flow[0], $p1 * $m1 * sqrt( $gamma / ( $r * $t1 ) ), 1e-8, 'adiabatic mass flux' );
}
my @adi_choked = call_fn( adiabatic_mass_flux => 1.4, 3e5, 300, 1e3, 287.05, 32 );
is( [ $adi_choked[2], $adi_choked[5] ], [ 1, 1 ], 'the adiabatic flow chokes at Mach 1' );
near(
    call_fn( volumetric_flow_at_reference => 2, 287.05, 101_325, 273.15 ),
    2 * 287.05 * 273.15 / 101_325,
    1e-14, 'volumetric_flow_at_reference'
);
is( call_fn( volumetric_flow_at_reference => 0, 287.05, 1e5, 300 ), 0, 'zero mass flow' );

# The f32 forms agree with the f64 forms.
my ( $a, $g32 ) = ( $rows{ISO}[0], undef );
($g32) = call_fn( isothermal_mass_flux_f32 => @{$a}[ 0, 7, 2 .. 6 ] );
near( $g32, $a->[1], 1e-3, 'isothermal_mass_flux_f32' );

# Given an invalid input, when a function runs, then it throws an error of the main module.
for my $case (
    [ isothermal_mass_flux            => 0,   4e5, 300, 287.05, 0.02, 100, 0.05 ],
    [ isothermal_mass_flux            => 5e5, 6e5, 300, 287.05, 0.02, 100, 0.05 ],
    [ isothermal_choke_pressure_ratio => -1 ],
    [ isothermal_outlet_pressure      => 5e5, 100,    300, 287.05, 0.02,   100, 0 ],
    [ isothermal_inlet_pressure       => 4e5, 100,    300, 287.05, 0.02,   -1,  0.05 ],
    [ adiabatic_mass_flux             => 0.5, 3e5,    300, 2e5,    287.05,  5 ],
    [ volumetric_flow_at_reference    => 1,   287.05, 0,   300 ],
    )
{
    my ( $name, @args ) = @{$case};
    isa_ok(
        dies { call_fn( $name, @args ) },
        ['Math::RiceMath::FluidCompressible::Error::InvalidInput'],
        "$name rejects an invalid input"
    );
    ok( dies { call_fn( $name, @args, 1 ) }, "$name rejects a wrong argument count" );
}

# Given the C header, when the module is read, then every pipe flow function is in it.
my %in_header = map { $_ => 1 }
    map { m/\Aint32_t\s+rm_comp_(\w+?)(?:_f32)?\(/msx ? $1 : () }
    read_lines(
    File::Spec->catfile( $root, 'capi', 'include', 'ricemath_fluid_compressible_pipe_flow.h' ) );
is( scalar keys %in_header, 6, 'the header has six pipe flow functions' );
my %in_module = map { $_ => 1 } $package->table_names;
is( [ sort grep { !$in_module{$_} } keys %in_header ],
    [], 'every pipe flow function of the header is in the module' );
done_testing;
1;
