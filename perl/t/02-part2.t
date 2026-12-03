package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::FluidCompressible ();

my $PKG = 'Math::RiceMath::FluidCompressible';

# Expected bits: one run of the Rust core through the C library, two inputs for each function:
# [ [arguments], bits of the f64 result, bits of the f32 result ].
my %EXPECT = (
    isentropic_temperature_ratio => [
        [ [ 1.4, 2 ],   '3ffccccccccccccc', '3fe66666' ],
        [ [ 1.3, 0.6 ], '3ff0dd2f1a9fbe77', '3f86e979' ],
    ],
    isentropic_pressure_ratio => [
        [ [ 1.4, 2 ],   '401f4c3c604da685', '40fa61e4' ],
        [ [ 1.3, 0.6 ], '3ff4186a0916d3e4', '3fa0c350' ],
    ],
    isentropic_density_ratio => [
        [ [ 1.4, 2 ],   '4011633dfc9ceabc', '408b19ef' ],
        [ [ 1.3, 0.6 ], '3ff310d92ff88315', '3f9886ca' ],
    ],
    isentropic_area_ratio => [
        [ [ 1.4, 2 ],   '3ffb000000000000', '3fd7ffff' ],
        [ [ 1.3, 0.6 ], '3ff3178756e35f9b', '3f98bc3a' ],
    ],
    fanno_temperature_ratio => [
        [ [ 1.4, 2 ],   '3fe5555555555556', '3f2aaaab' ],
        [ [ 1.3, 0.6 ], '3ff17511f9330174', '3f8ba88f' ],
    ],
    fanno_pressure_ratio => [
        [ [ 1.4, 2 ],   '3fda20bd700c2c3e', '3ed105ec' ],
        [ [ 1.3, 0.6 ], '3ffbdac8d58e5e1a', '3fded646' ],
    ],
    fanno_density_ratio => [
        [ [ 1.4, 2 ],   '3fe3988e1409212e', '3f1cc470' ],
        [ [ 1.3, 0.6 ], '3ff98784de711e99', '3fcc3c27' ],
    ],
    fanno_velocity_ratio => [
        [ [ 1.4, 2 ],   '3ffa20bd700c2c3e', '3fd105ec' ],
        [ [ 1.3, 0.6 ], '3fe40e2a335c43c1', '3f207151' ],
    ],
    fanno_total_pressure_ratio => [
        [ [ 1.4, 2 ],   '3ffb000000000000', '3fd7ffff' ],
        [ [ 1.3, 0.6 ], '3ff3178756e35f9b', '3f98bc3a' ],
    ],
    fanno_friction_parameter => [
        [ [ 1.4, 2 ],   '3fd385100cfed662', '3e9c2882' ],
        [ [ 1.3, 0.6 ], '3fe14ec2ebe3ac18', '3f0a7617' ],
    ],
    fanno_mach_from_friction_parameter => [
        [ [ 1.4, 0.3, 0 ], '3fe517ec4f8c85ae', '3f28bf62' ],
        [ [ 1.4, 0.3, 1 ], '3fffbb959de77452', '3ffddcac' ],
    ],
    fanno_mach_from_total_pressure_ratio => [
        [ [ 1.4, 1.5, 0 ], '3fdb8968810ab955', '3edc4b45' ],
        [ [ 1.4, 1.5, 1 ], '3ffdaa7d6e614bc1', '3fed53eb' ],
    ],
    fanno_mach_from_temperature_ratio => [
        [ [ 1.4, 0.8 ], '3ff94c583ada5b52', '3fca62c2' ],
        [ [ 1.3, 0.5 ], '40078d26149296ae', '403c6932' ],
    ],
    fanno_mach_from_pressure_ratio => [
        [ [ 1.4, 0.8 ], '3ff34913b58dddb3', '3f9a489d' ],
        [ [ 1.3, 0.5 ], '3ffc4ed762207680', '3fe276bb' ],
    ],
    isentropic_mach_from_temperature_ratio => [
        [ [ 1.4, 1.5 ], '3ff94c583ada5b53', '3fca62c2' ],
        [ [ 1.3, 2 ],   '4004a7e9cb8a3491', '40253f4f' ],
    ],
    isentropic_mach_from_pressure_ratio => [
        [ [ 1.4, 1.5 ], '3fe913bbe17ff634', '3f489ddf' ],
        [ [ 1.3, 2 ],   '3ff134ae9b5c417a', '3f89a575' ],
    ],
    isentropic_mach_from_density_ratio => [
        [ [ 1.4, 1.5 ], '3fee06808f5d1a58', '3f703404' ],
        [ [ 1.3, 2 ],   '3ff3dc9747a9f43f', '3f9ee4ba' ],
    ],
    isentropic_mach_from_area_ratio => [
        [ [ 1.4, 1.5, 0 ], '3fdb8968810ab955', '3edc4b45' ],
        [ [ 1.4, 1.5, 1 ], '3ffdaa7d6e614bc1', '3fed53eb' ],
    ],
    normal_shock_mach => [
        [ [ 1.4, 2 ],   '3fe279a74590331c', '3f13cd3a' ],
        [ [ 1.3, 1.5 ], '3fe6374a24de2345', '3f31ba51' ],
    ],
    normal_shock_pressure_ratio => [
        [ [ 1.4, 2 ],   '4012000000000000', '40900000' ],
        [ [ 1.3, 1.5 ], '40034de9bd37a6f5', '401a6f4e' ],
    ],
    normal_shock_density_ratio => [
        [ [ 1.4, 2 ],   '4005555555555556', '402aaaab' ],
        [ [ 1.3, 1.5 ], '3ffef40991f1a515', '3ff7a04e' ],
    ],
    normal_shock_temperature_ratio => [
        [ [ 1.4, 2 ],   '3ffaffffffffffff', '3fd7ffff' ],
        [ [ 1.3, 1.5 ], '3ff3f507e77b147d', '3f9fa83e' ],
    ],
    normal_shock_total_pressure_ratio => [
        [ [ 1.4, 2 ],   '3fe711660f73c86a', '3f388b34' ],
        [ [ 1.3, 1.5 ], '3feda29cd9d230b6', '3f6d14e6' ],
    ],
    normal_shock_pitot_ratio => [
        [ [ 1.4, 2 ],   '40168fcfb7686634', '40b47e7e' ],
        [ [ 1.3, 1.5 ], '400a1f750ad2b5f9', '4050fba8' ],
    ],
);

sub fn { my ($name) = @_; return $PKG->can($name) }

for my $name ( sort keys %EXPECT ) {
    for my $case ( @{ $EXPECT{$name} } ) {
        my ( $args, $d64, $d32 ) = @{$case};
        my $label = "$name(@{$args})";
        is( sprintf( '%016x', unpack 'Q', pack 'd', fn($name)->( @{$args} ) ), $d64, "$label f64" );
        is( sprintf( '%08x',  unpack 'L', pack 'f', fn( $name . '_f32' )->( @{$args} ) ),
            $d32, "$label f32" );
    }
}

# One error case for each module: the class and the fields of the C detail.
my $E      = 'Math::RiceMath::FluidCompressible::Error';
my @ERRORS = (
    [ isentropic_temperature_ratio           => [ 0.5, 2 ],      'InvalidInput', 1,  0, 'gamma' ],
    [ fanno_temperature_ratio                => [ 1.4, -1 ],     'InvalidInput', 1,  1, 'mach' ],
    [ fanno_mach_from_friction_parameter     => [ 1.4, 0.3, 7 ], 'InvalidInput', 1,  2, 'regime' ],
    [ isentropic_mach_from_temperature_ratio => [ 1.4, 0.5 ],    'NoValue',      2, -1, q{} ],
    [ normal_shock_mach                      => [ 1.4, 0.5 ],    'InvalidInput', 1,  1, 'mach' ],
);
for my $case (@ERRORS) {
    my ( $name, $args, $class, $kind, $position, $field ) = @{$case};
    my $err = dies { fn($name)->( @{$args} ) };
    isa_ok( $err, ["${E}::$class"], $name );
    isa_ok( $err, [$E],             "$name base class" );
    is( $err->kind,     $kind,                           "$name kind" );
    is( $err->position, $position,                       "$name position" );
    is( $err->field,    $field,                          "$name field" );
    is( $err->status,   $kind + 256 * ( $position + 1 ), "$name status" );
    like( $err->reason, qr/\S/msx, "$name reason" );
    is( "$err", $err->message, "$name stringifies" );
    ok( length $err->kind_name, "$name kind_name" );
}

like( dies { fn('isentropic_pressure_ratio')->(1.4) },
    qr/needs\s2\sarguments/msx, 'argument count' );
is( fn('fanno_mach_from_friction_parameter')->( 1.4, 0.3, 'supersonic' ),
    fn('fanno_mach_from_friction_parameter')->( 1.4, 0.3, 1 ),
    'regime by name'
);

# Every name of @EXPORT_OK has POD.
my $pod = do {
    open my $fh, '<', $INC{'Math/RiceMath/FluidCompressible.pm'} or croak "pod: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close pod: $!";
    $text;
};
my @missing
    = grep { $pod !~ m{^=item\s[^\n]*\b\Q$_\E\b}msx } @Math::RiceMath::FluidCompressible::EXPORT_OK;
is( \@missing,                                            [], 'every name of @EXPORT_OK has POD' );
is( scalar @Math::RiceMath::FluidCompressible::EXPORT_OK, 48, '24 functions and 24 twins' );

# Missing library: the class names the path of the variable.
{
    local $ENV{RICEMATH_FLUID_COMPRESSIBLE_LIB} = '/nonexistent/lib.so';
    my $err = dies { Math::RiceMath::FluidCompressible::FFI::library_path() };
    isa_ok( $err, ["${E}::LibraryNotFound"], 'LibraryNotFound' );
    like( "$err", qr{/nonexistent/lib[.]so}msx, 'names the variable path' );
}

done_testing;

1;
