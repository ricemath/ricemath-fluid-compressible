package Replay;
use strict;
use warnings;
use Carp qw(croak);

# Each entry names a public sub and the positions of its integer arguments.
my %POSITIONS = (
    isentropic_temperature_ratio                => [],
    isentropic_pressure_ratio                   => [],
    isentropic_density_ratio                    => [],
    isentropic_area_ratio                       => [],
    fanno_temperature_ratio                     => [],
    fanno_pressure_ratio                        => [],
    fanno_density_ratio                         => [],
    fanno_velocity_ratio                        => [],
    fanno_total_pressure_ratio                  => [],
    fanno_friction_parameter                    => [],
    fanno_mach_from_friction_parameter          => [2],
    fanno_mach_from_total_pressure_ratio        => [2],
    fanno_mach_from_temperature_ratio           => [],
    fanno_mach_from_pressure_ratio              => [],
    isentropic_mach_from_temperature_ratio      => [],
    isentropic_mach_from_pressure_ratio         => [],
    isentropic_mach_from_density_ratio          => [],
    isentropic_mach_from_area_ratio             => [2],
    normal_shock_mach                           => [],
    normal_shock_pressure_ratio                 => [],
    normal_shock_density_ratio                  => [],
    normal_shock_temperature_ratio              => [],
    normal_shock_total_pressure_ratio           => [],
    normal_shock_pitot_ratio                    => [],
    normal_shock_mach_from_pressure_ratio       => [],
    normal_shock_mach_from_density_ratio        => [],
    normal_shock_mach_from_temperature_ratio    => [],
    normal_shock_mach_from_downstream_mach      => [],
    normal_shock_mach_from_total_pressure_ratio => [],
    oblique_shock_deflection                    => [],
    oblique_shock_downstream_mach               => [],
    oblique_shock_max_deflection                => [],
    oblique_shock_max_deflection_wave_angle     => [],
    oblique_shock_sonic_wave_angle              => [],
    oblique_shock_sonic_deflection              => [],
    oblique_shock_wave_angle                    => [3],
    prandtl_meyer_angle                         => [],
    prandtl_meyer_max_angle                     => [],
    prandtl_meyer_mach                          => [],
    expansion_fan_mach                          => [],
    mach_angle                                  => [],
    rayleigh_pressure_ratio                     => [],
    rayleigh_temperature_ratio                  => [],
    rayleigh_density_ratio                      => [],
    rayleigh_velocity_ratio                     => [],
    rayleigh_total_temperature_ratio            => [],
    rayleigh_total_pressure_ratio               => [],
    rayleigh_mach_from_total_temperature_ratio  => [2],
    rayleigh_mach_from_total_pressure_ratio     => [2],
    rayleigh_mach_from_pressure_ratio           => [],
);

sub table {
    require Math::RiceMath::FluidCompressible;
    my $package = 'Math::RiceMath::FluidCompressible';
    my %table;
    for my $name ( keys %POSITIONS ) {
        $table{$name} = {
            f64       => $package->can($name),
            f32       => $package->can( $name . '_f32' ),
            positions => $POSITIONS{$name},
        };
        croak "missing public sub $name" if !$table{$name}{f64} || !$table{$name}{f32};
    }
    return \%table;
}

sub from_bits {
    my ($hex) = @_;
    croak "invalid f64 bits: $hex" if $hex !~ /\A[0-9a-f]{16}\z/msx;
    return unpack 'd<', pack 'Q<', unpack 'Q>', pack 'H*', $hex;
}

sub bits {
    my ($value) = @_;
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

sub single_bits {
    my ($value) = @_;
    return sprintf '%08x', unpack 'L<', pack 'f<', $value;
}

sub decode {
    my ($line) = @_;
    chomp $line;
    my ( $tag, $kind, $function, $branch, $args, $status, $result, $field ) = split /\t/msx, $line,
        -1;
    croak "invalid R line: $line"
        if scalar( split /\t/msx, $line, -1 ) != 8
        || $tag ne 'R'
        || $kind   !~ /\Af(?:32|64)\z/msx
        || $branch !~ /\A(?:-1|0|1)\z/msx
        || $status !~ /\A[0-9]+\z/msx;
    return {
        kind     => $kind,
        function => $function,
        branch   => 0 + $branch,
        args     => [ map { from_bits($_) } split /,/msx, $args ],
        status   => 0 + $status,
        result   => $result,
        field    => $field,
    };
}

sub read_results {
    my $path = $ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS};
    croak 'RICEMATH_FLUID_COMPRESSIBLE_RESULTS is not set' if !defined $path || !length $path;
    open my $fh, '<', $path or croak "open Rust results $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close Rust results $path: $!";
    my @rows;
    my $end;
    for my $line (@lines) {
        if ( $line =~ /\AR\t/msx ) {
            croak 'R line after END' if defined $end;
            push @rows, decode($line);
        }
        elsif ( $line =~ /\AEND[ ]([0-9]+)\s*\z/msx ) {
            croak 'duplicate END' if defined $end;
            $end = 0 + $1;
        }
        else {
            croak "invalid Rust results line: $line";
        }
    }
    croak 'Rust results missing END' if !defined $end;
    return ( \@rows, $end );
}

sub compare {
    my ( $row, $table ) = @_;
    my $name  = $row->{function};
    my $kind  = $row->{kind};
    my $entry = $table->{$name};
    return "unknown function $name" if !$entry;
    my @args = @{ $row->{args} };
    for my $position ( @{ $entry->{positions} } ) {
        splice @args, $position, 0, $row->{branch};
    }
    my ( $value, $error );
    my $ok = eval { $value = $entry->{$kind}->(@args); 1 };
    $error = $@ if !$ok;
    my $want = $row->{status} ? "$row->{status} $row->{field}" : "0 $row->{result} $row->{field}";
    my $got;
    if ($ok) {

        # Even f32 results are encoded after conversion to f64 by fixture_results.rs.
        $got = '0 ' . bits($value) . ' -';
    }
    elsif ( ref $error && eval { $error->isa('Math::RiceMath::FluidCompressible::Error') } ) {

        # The Rust replay stores the error kind; the C status also encodes argument position.
        $got = ( $error->status & 255 ) . q{ } . ( length $error->field ? $error->field : q{-} );
    }
    else {
        $got = "unexpected exception: $error";
    }
    return if $got eq $want;
    return "$kind $name(@args) branch $row->{branch}: Rust $want, Perl $got";
}

1;
__END__

=head1 NAME

Replay - compare Perl binding calls with native Rust fixture results

=head1 DESCRIPTION

Reads the C<RICEMATH_FLUID_COMPRESSIBLE_RESULTS> file and dispatches its rows
through the public Perl subs. Compares result bits, error kinds and input fields.

=cut
