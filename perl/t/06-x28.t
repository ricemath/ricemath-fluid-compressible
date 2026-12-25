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
require Math::RiceMath::FluidCompressible::X28;
my $package = 'Math::RiceMath::FluidCompressible::X28';

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    chomp @lines;
    return @lines;
}

# Given the bits of the Rust crate (tests/data/plain_api.txt), when each function runs at the
# three pinned points, then the result bits are equal.
my %bits;
for my $line ( read_lines( File::Spec->catfile( $root, 'tests', 'data', 'plain_api.txt' ) ) ) {
    next if $line =~ /\A\#/msx || $line !~ /\tbits:|\Abits:/msx;
    my ( $key, $value ) = split /\t/msx, $line, 2;
    $bits{$key} = [ split /,/msx, $value ];
}
my %points = (
    conical_shock_flow_taylor_maccoll =>
        [ [ 1.3, 2.0, 0.7 ], [ 1.4, 2.5, 0.8 ], [ 1.6, 3.0, 0.9 ] ],
    shock_polar_velocity => [ [ 1.3, 2.0, 0.7 ], [ 1.4, 2.5, 0.8 ], [ 1.6, 3.0, 0.9 ] ],
    shock_polar_pressure => [ [ 1.3, 2.0, 0.7 ], [ 1.4, 2.5, 0.8 ], [ 1.6, 3.0, 0.9 ] ],
    end_wall_reflected_shock_pressure_ratio     => [ [ 1.3, 2.0 ], [ 1.4, 2.5 ], [ 1.6, 3.0 ] ],
    conical_shock_max_cone_angle_taylor_maccoll => [ [ 1.3, 2.0 ], [ 1.4, 2.5 ], [ 1.6, 3.0 ] ],
    conical_shock_wave_angle_taylor_maccoll     =>
        [ [ 1.3, 2.0, 0.15, 'weak' ], [ 1.4, 2.5, 0.2, 'strong' ], [ 1.6, 3.0, 0.25, 'weak' ] ],
    oblique_shock_regular_reflection =>
        [ [ 1.3, 2.0, 0.6, 'weak' ], [ 1.4, 2.5, 0.55, 'strong' ], [ 1.6, 3.0, 0.5, 'weak' ] ],
    vibrational_gamma           => [ [ 1.3, 3055, 500 ], [ 1.4, 3055, 800 ], [ 1.6, 3055, 1000 ] ],
    vibrational_isentropic_mach =>
        [ [ 1.3, 3055, 2000, 500 ], [ 1.4, 3055, 2000, 800 ], [ 1.6, 3055, 2000, 1000 ] ],
    vibrational_isentropic_pressure_ratio =>
        [ [ 1.3, 3055, 2000, 500 ], [ 1.4, 3055, 2000, 800 ], [ 1.6, 3055, 2000, 1000 ] ],
    vibrational_normal_shock =>
        [ [ 1.3, 3055, 2.0, 500 ], [ 1.4, 3055, 2.5, 800 ], [ 1.6, 3055, 3.0, 1000 ] ],
);
for my $name ( sort keys %points ) {
    for my $single ( 0, 1 ) {
        my $sub = $package->can( $single ? "${name}_f32" : $name ) or croak "no sub $name";
        for my $i ( 0 .. 2 ) {
            my @got  = $sub->( @{ $points{$name}[$i] } );
            my $want = $bits{ sprintf 'bits:%s:%s:%d', $name, $single ? 'f32' : 'f64', $i };
            my @same = map {
                $single
                    ? pack( 'f<', $got[$_] ) eq pack( 'L<', $want->[$_] )
                    : pack( 'd<', $got[$_] ) eq pack( 'Q<', $want->[$_] )
            } 0 .. $#{$want};
            is( scalar @got, scalar @{$want}, "$name point $i has the number of results" );
            ok( ( !grep { !$_ } @same ),
                "$name point $i" . ( $single ? ' f32' : ' f64' ) . ' bits' );
        }
    }
}

# Given an invalid input, when a function runs, then it throws an error of the main module.
for my $case (
    [ shock_polar_pressure                    => 0.5, 2.0, 0.7 ],
    [ end_wall_reflected_shock_pressure_ratio => 1.4, 0.5 ],
    [ vibrational_normal_shock                => 1.4, -1, 2.0, 500 ],
    )
{
    my ( $name, @args ) = @{$case};
    ok( dies { $package->can($name)->(@args) },      "$name rejects an invalid input" );
    ok( dies { $package->can($name)->( @args, 1 ) }, "$name rejects a wrong argument count" );
}
isa_ok(
    dies { shock_polar_pressure_call() },
    ['Math::RiceMath::FluidCompressible::Error::InvalidInput'],
    'the error class'
);

# Given the C header, when the module is read, then every X28 function is in it.
my @listed = read_lines(
    File::Spec->catfile( $root, 'capi', 'include', 'ricemath_fluid_compressible_x28.h' ) );
my %in_header = map { $_ => 1 }
    map { m/\Aint32_t rm_comp_(\w+?)(?:_f32)?\(/msx ? $1 : () } @listed;
my %in_module = map { $_ => 1 } $package->table_names;
is( [ sort grep { !$in_module{$_} } keys %in_header ],
    [], 'every X28 function of the header is in the module' );

sub shock_polar_pressure_call { return $package->can('shock_polar_pressure')->( 0.5, 2.0, 0.7 ) }
done_testing;
1;
