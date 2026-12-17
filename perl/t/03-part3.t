package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::FluidCompressible ();
use FindBin                           ();
use lib "$FindBin::Bin/lib";
use NativeLib ();
if ( defined( my $why = NativeLib::skip_reason() ) ) { plan skip_all => $why }
my $PKG   = 'Math::RiceMath::FluidCompressible';
my @NAMES = qw(
    normal_shock_mach_from_pressure_ratio
    normal_shock_mach_from_density_ratio
    normal_shock_mach_from_temperature_ratio
    normal_shock_mach_from_downstream_mach
    normal_shock_mach_from_total_pressure_ratio
    oblique_shock_deflection
    oblique_shock_downstream_mach
    oblique_shock_max_deflection
    oblique_shock_max_deflection_wave_angle
    oblique_shock_sonic_wave_angle
    oblique_shock_sonic_deflection
    oblique_shock_wave_angle
    prandtl_meyer_angle
    prandtl_meyer_max_angle
    prandtl_meyer_mach
    expansion_fan_mach
    mach_angle
    rayleigh_pressure_ratio
    rayleigh_temperature_ratio
    rayleigh_density_ratio
    rayleigh_velocity_ratio
    rayleigh_total_temperature_ratio
    rayleigh_total_pressure_ratio
    rayleigh_mach_from_total_temperature_ratio
    rayleigh_mach_from_total_pressure_ratio
    rayleigh_mach_from_pressure_ratio
);
sub fn { my ($name) = @_; return $PKG->can($name) }

# Expected bits come from one native Rust core run by the gate's fixture_results
# example. Select two distinct valid inputs for each function and precision.
sub check_results {
    my $have = -e q{target/perl/fixture_results.tsv};
    plan skip_all => q{repository checkout required}
        if !$have && !$ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS};
    my $results = $ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS} // 'target/perl/fixture_results.tsv';
    open my $fh, '<', $results or croak "Rust results: $!";
    my @lines = <$fh>;
    close $fh or croak "close Rust results: $!";
    my %wanted = map { $_ => 1 } @NAMES;
    my %seen;

    for my $line (@lines) {
        chomp $line;
        my ( $tag, $type, $name, $branch, $inputs, $status, $bits ) = split /\t/msx, $line;
        next if $tag ne 'R' || !$wanted{$name} || $status;
        my $key = "$name $type";
        next if scalar keys %{ $seen{$key} // {} } >= 2;
        next if $seen{$key}{ $inputs . $branch }++;
        my @args = map { unpack 'd>', pack 'H*', $_ } split /,/msx, $inputs;
        push @args, $branch if $branch >= 0;
        my $suffix   = $type eq 'f32' ? '_f32' : q{};
        my $got      = fn( $name . $suffix )->(@args);
        my $expected = unpack 'd>', pack 'H*', $bits;
        my $format   = $type eq 'f32' ? 'f' : 'd';
        is( pack( $format, $got ), pack( $format, $expected ), "$key Rust bits ($inputs,$branch)" );
    }
    for my $name (@NAMES) {
        for my $type (qw(f64 f32)) {
            is( scalar keys %{ $seen{"$name $type"} // {} }, 2, "$name $type has two inputs" );
        }
    }

    return;
}
check_results();

# One error per module, checked against the detail returned by its C entry point.
my @ERRORS = (
    [ normal_shock_mach_from_pressure_ratio => [ 0.5, 2 ], [qw(gamma ratio)], 'InvalidInput' ],
    [ oblique_shock_deflection => [ 1.4, 0.5, 1 ], [qw(gamma mach beta)], 'InvalidInput' ],
    [   oblique_shock_wave_angle => [ 1.4, 2, 0.1, 7 ],
        [qw(gamma mach theta branch)], 'InvalidInput'
    ],
    [ prandtl_meyer_mach     => [ 1.4, 100 ], [qw(gamma nu)],   'NoValue' ],
    [ rayleigh_density_ratio => [ 1.4, 0 ],   [qw(gamma mach)], 'InvalidInput' ],
    [   rayleigh_mach_from_total_temperature_ratio => [ 1.4, 0.5, 7 ],
        [qw(gamma ratio regime)], 'InvalidInput'
    ],
);

sub check_error {
    my ( $case, $float ) = @_;
    my ( $name, $args, $fields, $class ) = @{$case};
    my $suffix = $float eq 'float' ? '_f32' : q{};
    my @types  = map { /\A(?:branch|regime)\z/msx ? 'sint32' : $float } @{$fields};
    my $ffi    = Math::RiceMath::FluidCompressible::FFI::ffi();
    my $c
        = $ffi->function( "rm_comp_$name$suffix" =>
            [ @types, "$float*", 'record(Math::RiceMath::FluidCompressible::FFI::Detail)*' ] =>
            'sint32' );
    my $detail = Math::RiceMath::FluidCompressible::FFI::Detail->new;
    my $out    = 0;
    my $status = $c->call( @{$args}, \$out, $detail );
    my $err    = dies { fn( $name . $suffix )->( @{$args} ) };
    isa_ok( $err, ["Math::RiceMath::FluidCompressible::Error::$class"], "$name$suffix class" );
    is( $err->status, $status,       "$name$suffix status" );
    is( $err->kind,   $status & 255, "$name$suffix kind" );
    my $kind_name = $ffi->function( rm_comp_error_kind_name => ['sint32'] => 'string' );
    is( $err->kind_name, $kind_name->call($status), "$name$suffix kind name" );
    is( $err->position,  ( $status >> 8 ) - 1,      "$name$suffix position" );

    for my $field (qw(field reason)) {
        my $value = ( split /\0/msx, $detail->$field )[0] // q{};
        is( $err->$field, $value, "$name$suffix $field" );
    }
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        my $value = $detail->set & $bit ? $detail->$field : undef;
        is( $err->$field, $value, "$name$suffix $field" );
        $bit <<= 1;
    }
    return;
}
for my $case (@ERRORS) {
    check_error( $case, 'double' );
    check_error( $case, 'float' );
}
for my $suffix ( q{}, '_f32' ) {
    for my $branch ( [ weak => 0 ], [ strong => 1 ] ) {
        is( fn("oblique_shock_wave_angle$suffix")->( 1.4, 2, 0.1, $branch->[0] ),
            fn("oblique_shock_wave_angle$suffix")->( 1.4, 2, 0.1, $branch->[1] ),
            "$branch->[0]$suffix branch by name"
        );
    }
}

# Every exported function, including its f32 twin, is documented.
my $pod = do {
    open my $source, '<', $INC{'Math/RiceMath/FluidCompressible.pm'} or croak "POD: $!";
    local $/ = undef;
    my $text = <$source>;
    close $source or croak "close POD: $!";
    ( split /__END__/msx, $text, 2 )[1];
};
my %exported = map { $_ => 1 } @Math::RiceMath::FluidCompressible::EXPORT_OK;
for my $name (@NAMES) {
    ok( $exported{$name} && $exported{ $name . '_f32' }, "$name and f32 twin exported" );
}
my @missing
    = grep { $pod !~ m{^\s{4}[^\n]*\b\Q$_\E\b}msx } @Math::RiceMath::FluidCompressible::EXPORT_OK;
is( \@missing, [], 'every export has POD' );
done_testing;
1;
