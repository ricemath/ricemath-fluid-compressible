package Math::RiceMath::FluidCompressible;
use strict;
use warnings;
use feature 'state';
use Carp         qw(croak carp);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::FluidCompressible::Error;
use Math::RiceMath::FluidCompressible::FFI;
our $VERSION = 'v0.1.2';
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

sub _throw_u {
    my ( $code, $d ) = @_;
    return _throw( $code, $d ) if ( $code & 255 ) < 7;
    state $u_name = $FFI_CLASS->can('ffi')->()
        ->function( rm_fluid_compressible_u_status_name => ['sint32'] => 'string' );
    my $kind  = $code & 255;
    my $class = $Math::RiceMath::FluidCompressible::Error::KIND_CLASS{$kind}
        || 'Math::RiceMath::FluidCompressible::Error::UnknownError';
    return $class->throw(
        status    => $code,
        kind      => $kind,
        kind_name => $u_name->call($code),
        field     => ( split /\0/msx, $d->field )[0]  // q{},
        reason    => ( split /\0/msx, $d->reason )[0] // q{},
        position  => ( $code >> 8 ) - 1,
    );
}

# An error of the measured path that the C library does not report (a bad record).
sub _bad_record {
    my ( $kind, $field, $reason, $position ) = @_;
    my $class = "Math::RiceMath::FluidCompressible::Error::$kind";
    return $class->throw(
        status    => 0,
        kind      => $kind eq 'BadStdDev' ? 7             : 1,
        kind_name => $kind eq 'BadStdDev' ? 'bad_std_dev' : 'invalid_input',
        field     => $field,
        reason    => $reason,
        position  => $position,
    );
}

# Splits one measured argument into (value, std_dev). A plain number is exact.
sub _split_arg {
    my ( $arg, $name, $position ) = @_;
    if ( !ref $arg ) {
        return ( $arg, 0 ) if looks_like_number( $arg // q{} );
        return _bad_record( 'InvalidInput', $name, 'the value is not a number', $position );
    }
    my $class = blessed $arg;
    if ( defined $class ) {
        return _bad_record(
            'InvalidInput',
            $name,
            "a $class object is not accepted: an Uncertain object carries correlations that this call"
                . ' would lose without a message; pass { value => ..., std_dev => ... } and combine'
                . ' the gradient with your own correlation matrix',
            $position
        );
    }
    if ( ref $arg ne 'HASH' ) {
        return _bad_record( 'InvalidInput', $name,
            'expected a number or { value => ..., std_dev => ... }', $position );
    }
    my @extra = grep { $_ ne 'value' && $_ ne 'std_dev' } keys %{$arg};
    return _bad_record( 'InvalidInput', $name, "unknown record key $extra[0]", $position )
        if @extra;
    my ( $v, $s ) = @{$arg}{qw(value std_dev)};
    return _bad_record( 'InvalidInput', $name, 'the value is not a number', $position )
        if !( defined $v && !ref $v && looks_like_number($v) );
    $s = 0 if !defined $s;
    return _bad_record( 'BadStdDev', 'std_dev', 'std_dev is negative, infinite or NaN', $position )
        if ref $s || !looks_like_number($s);
    return ( $v, $s );
}

# Builds the measured form of one function; it is made at the first measured call.
sub _make_measured {
    my ( $name, $args, $float ) = @_;
    my @real      = grep { $_ ne 'regime' && $_ ne 'branch' } @{$args};
    my $n         = scalar @real;
    my @code      = grep { $_ eq 'regime' || $_ eq 'branch' } @{$args};
    my $f32       = $float eq 'float';
    my $out_class = 'Math::RiceMath::FluidCompressible::FFI::MeasuredOut' . ( $f32 ? 'F32' : q{} );
    my $c;
    return sub {
        my @in = @_;
        $c ||= $FFI_CLASS->can('ffi')->()->function(
                  "rm_comp_$name"
                . ( $f32 ? '_f32' : q{} )
                . '_propagate' => [
                "$float\[$n]",         "$float\[$n]", 'opaque', ( map {'sint32'} @code ),
                "record($out_class)*", "$float\[$n]",
                'record(Math::RiceMath::FluidCompressible::FFI::Detail)*'
                ] => 'sint32'
        );
        my ( @values, @devs, $code );
        my $pos = 0;
        for my $i ( 0 .. $#in ) {
            my $arg_name = $args->[$i];
            if ( $arg_name eq 'regime' || $arg_name eq 'branch' ) {
                $code = exists $REGIME{ lc( $in[$i] // q{} ) } ? $REGIME{ lc $in[$i] } : $in[$i];
                next;
            }
            my ( $v, $s ) = _split_arg( $in[$i], $arg_name, $pos++ );
            push @values, $v;
            push @devs,   $s;
        }
        my $d    = Math::RiceMath::FluidCompressible::FFI::Detail->new;
        my $out  = $out_class->new;
        my @grad = (0) x $n;
        my $rc   = $c->call( \@values, \@devs, undef, ( @code ? ($code) : () ), $out, \@grad, $d );
        _throw_u( $rc, $d ) if $rc;
        return _measured_result( $out, \@grad, \@real );
    };
}

# The result record: value, std_dev, gradient, and the reason of each output that is undef.
sub _measured_result {
    my ( $out, $grad, $real ) = @_;
    my $note   = $out->note;
    my %result = ( value => $out->value, std_dev => $out->std_dev, gradient => [ @{$grad} ] );
    my %unavailable;
    if ( ( $note & 255 ) == 2 ) {
        my $reason = 'the output has no correct standard deviation';
        for my $key (qw(value std_dev)) {
            next if $result{$key} == $result{$key};
            $result{$key}      = undef;
            $unavailable{$key} = $reason;
        }
        if ( grep { $_ != $_ } @{$grad} ) {
            $result{gradient}      = undef;
            $unavailable{gradient} = $reason;
        }
        if ( !defined $result{value} && !defined $result{std_dev} ) {
            Math::RiceMath::FluidCompressible::Error::Unavailable->throw(
                status    => 9,
                kind      => 9,
                kind_name => 'unavailable',
                field     => q{},
                reason    => $reason,
                position  => -1,
            );
        }
    }
    elsif ( ( $note & 255 ) == 1 ) {
        my $at = ( $note >> 8 ) - 1;
        carp 'near_limit: '
            . ( $at >= 0 && $at < @{$real} ? "input $real->[$at]" : 'a seam' )
            . ' is within 2 standard deviations of a limit';
    }
    $result{unavailable} = \%unavailable;
    return \%result;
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
    my $count    = scalar @{$args};
    my $measured = _make_measured( $name, $args, $float );
    return sub {
        croak "$name needs $count arguments" if @_ != $count;
        for (@_) {
            return $measured->(@_) if ref;
        }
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

Math::RiceMath::FluidCompressible - perfect-gas compressible flow relations

=head1 VERSION

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FluidCompressible qw(
        isentropic_pressure_ratio normal_shock_mach mach_angle
    );
    printf "p0/p = %.6f\n", isentropic_pressure_ratio(1.4, 2);
    printf "M2 = %.6f\n", normal_shock_mach(1.4, 2);
    printf "Mach angle = %.6f rad\n", mach_angle(2);

=head1 DESCRIPTION

This module calculates one-dimensional flow of a perfect gas with constant C<gamma>. It covers isentropic flow, normal and oblique shocks, Prandtl-Meyer expansion, Fanno flow with friction, and Rayleigh flow with heat exchange. Ratios have no unit. Angles are in radians. A star denotes the sonic reference state. Index 0 denotes stagnation. Indices 1 and 2 denote upstream and downstream.

The binding calls the verified Rust core through the C<ricemath-fluid-compressible-capi> C shared library via L<FFI::Platypus>. Get prebuilt libraries at L<https://github.com/ricemath/ricemath-fluid-compressible/releases>. Set C<RICEMATH_COMPRESSIBLE_LIB> to select a library file.

=head1 INSTALLATION

Use Perl 5.20 or later and L<FFI::Platypus> 2.00 or later. Install the Perl distribution:

    cpanm Math::RiceMath::FluidCompressible

C<cpanm> installs the C library through L<Alien::RiceMath>. If L<Alien::RiceMath> is not installed, get the prebuilt C<ricemath-fluid-compressible-capi> shared library from L<https://github.com/ricemath/ricemath-fluid-compressible/releases> and set C<RICEMATH_COMPRESSIBLE_LIB> to its full path before you load the module.

The distribution does not contain the native library. The loader accepts C<.so>, C<.dylib>, or C<.dll> for the platform. It also accepts the old variable C<RICEMATH_FLUID_COMPRESSIBLE_LIB>. A set variable must name an existing file. See L<Math::RiceMath::FluidCompressible::FFI> for the search order. The library loads once. Later variable changes have no effect.

=head1 EXPORTS

Nothing is exported by default. C<@EXPORT_OK> lists all 100 names under L</FUNCTIONS>. Name the functions in the import list, as in the synopsis. Names without a suffix use f64. Each C<_f32> variant uses f32.

=head1 FUNCTIONS

Each call returns one Perl number. Each C<gamma> is finite and greater than 1. C<mach> is speed divided by the local speed of sound. Every numeric input must be finite. The limits below apply after conversion to the selected float type. C<regime> selects C<'subsonic'> (0) or C<'supersonic'> (1). C<branch> selects C<'weak'> (0) or C<'strong'> (1). String selectors ignore case.

The examples assume that you import both names. Each example prints an f64 result and an f32 result. Each pair shares its call form, domains, return quantity and errors. Add C<_f32> to the name for single precision. It rounds floating inputs to f32, computes in f32, and widens the result exactly to a Perl number. See L</ERRORS> for the full class names and common failures, including a wrong argument count.

=head2 isentropic_temperature_ratio / isentropic_temperature_ratio_f32

Call: C<isentropic_temperature_ratio($gamma, $mach)>. Returns one Perl number. The ratio T0/T, the stagnation temperature over the local temperature (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", isentropic_temperature_ratio(1.4, 2), isentropic_temperature_ratio_f32(1.4, 2);

=head2 isentropic_pressure_ratio / isentropic_pressure_ratio_f32

Call: C<isentropic_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p0/p, the stagnation pressure over the local pressure (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", isentropic_pressure_ratio(1.4, 2), isentropic_pressure_ratio_f32(1.4, 2);

=head2 isentropic_density_ratio / isentropic_density_ratio_f32

Call: C<isentropic_density_ratio($gamma, $mach)>. Returns one Perl number. The ratio rho0/rho, the stagnation density over the local density (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", isentropic_density_ratio(1.4, 2), isentropic_density_ratio_f32(1.4, 2);

=head2 isentropic_area_ratio / isentropic_area_ratio_f32

Call: C<isentropic_area_ratio($gamma, $mach)>. Returns one Perl number. The ratio A/A*, the flow area over the throat area (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", isentropic_area_ratio(1.4, 2), isentropic_area_ratio_f32(1.4, 2);

=head2 fanno_temperature_ratio / fanno_temperature_ratio_f32

Call: C<fanno_temperature_ratio($gamma, $mach)>. Returns one Perl number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_temperature_ratio(1.4, 2), fanno_temperature_ratio_f32(1.4, 2);

=head2 fanno_pressure_ratio / fanno_pressure_ratio_f32

Call: C<fanno_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_pressure_ratio(1.4, 2), fanno_pressure_ratio_f32(1.4, 2);

=head2 fanno_density_ratio / fanno_density_ratio_f32

Call: C<fanno_density_ratio($gamma, $mach)>. Returns one Perl number. The ratio rho/rho*, the density over the density at Mach 1 (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_density_ratio(1.4, 2), fanno_density_ratio_f32(1.4, 2);

=head2 fanno_velocity_ratio / fanno_velocity_ratio_f32

Call: C<fanno_velocity_ratio($gamma, $mach)>. Returns one Perl number. The ratio u/u*, the speed over the speed at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_velocity_ratio(1.4, 2), fanno_velocity_ratio_f32(1.4, 2);

=head2 fanno_total_pressure_ratio / fanno_total_pressure_ratio_f32

Call: C<fanno_total_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_total_pressure_ratio(1.4, 2), fanno_total_pressure_ratio_f32(1.4, 2);

=head2 fanno_friction_parameter / fanno_friction_parameter_f32

Call: C<fanno_friction_parameter($gamma, $mach)>. Returns one Perl number. The friction parameter 4 f L* / D (no unit), a measure of the duct length that is left before Mach 1 (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", fanno_friction_parameter(1.4, 2), fanno_friction_parameter_f32(1.4, 2);

=head2 fanno_mach_from_friction_parameter / fanno_mach_from_friction_parameter_f32

Call: C<fanno_mach_from_friction_parameter($gamma, $value, $regime)>. Returns one Perl number. The Mach number (no unit) on the branch that you chose. C<value>: It is finite and at least 0. On the supersonic branch it is below (gamma + 1) / (2 gamma) * ln((gamma + 1) / (gamma - 1)) - 1 / gamma. Zero gives Mach 1. The factor f in 4 f L* / D is the Fanning factor. The Darcy factor is 4 f. Errors: C<gamma> or the input value is outside its allowed range (C<Error::InvalidInput>). A supersonic value at or above the limit gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", fanno_mach_from_friction_parameter(1.4, 0.3, 'subsonic'), fanno_mach_from_friction_parameter_f32(1.4, 0.3, 'subsonic');

=head2 fanno_mach_from_total_pressure_ratio / fanno_mach_from_total_pressure_ratio_f32

Call: C<fanno_mach_from_total_pressure_ratio($gamma, $ratio, $regime)>. Returns one Perl number. The Mach number (no unit) on the branch that you chose. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", fanno_mach_from_total_pressure_ratio(1.4, 1.5, 'subsonic'), fanno_mach_from_total_pressure_ratio_f32(1.4, 1.5, 'subsonic');

=head2 fanno_mach_from_temperature_ratio / fanno_mach_from_temperature_ratio_f32

Call: C<fanno_mach_from_temperature_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit). C<ratio>: It is finite, above 0 and at most (gamma + 1) / 2. The upper endpoint gives Mach 0. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio of 0 or above (gamma + 1) / 2 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", fanno_mach_from_temperature_ratio(1.4, 1.1), fanno_mach_from_temperature_ratio_f32(1.4, 1.1);

=head2 fanno_mach_from_pressure_ratio / fanno_mach_from_pressure_ratio_f32

Call: C<fanno_mach_from_pressure_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit). C<ratio>: It is finite and above 0. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio of 0 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", fanno_mach_from_pressure_ratio(1.4, 1.5), fanno_mach_from_pressure_ratio_f32(1.4, 1.5);

=head2 isentropic_mach_from_temperature_ratio / isentropic_mach_from_temperature_ratio_f32

Call: C<isentropic_mach_from_temperature_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit), at least 0. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", isentropic_mach_from_temperature_ratio(1.4, 1.8), isentropic_mach_from_temperature_ratio_f32(1.4, 1.8);

=head2 isentropic_mach_from_pressure_ratio / isentropic_mach_from_pressure_ratio_f32

Call: C<isentropic_mach_from_pressure_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit), at least 0. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", isentropic_mach_from_pressure_ratio(1.4, 7.8), isentropic_mach_from_pressure_ratio_f32(1.4, 7.8);

=head2 isentropic_mach_from_density_ratio / isentropic_mach_from_density_ratio_f32

Call: C<isentropic_mach_from_density_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit), at least 0. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", isentropic_mach_from_density_ratio(1.4, 4.3), isentropic_mach_from_density_ratio_f32(1.4, 4.3);

=head2 isentropic_mach_from_area_ratio / isentropic_mach_from_area_ratio_f32

Call: C<isentropic_mach_from_area_ratio($gamma, $ratio, $regime)>. Returns one Perl number. The Mach number (no unit) on the branch that you chose. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", isentropic_mach_from_area_ratio(1.4, 1.6875, 'supersonic'), isentropic_mach_from_area_ratio_f32(1.4, 1.6875, 'supersonic');

=head2 normal_shock_mach / normal_shock_mach_f32

Call: C<normal_shock_mach($gamma, $mach)>. Returns one Perl number. The Mach number after the shock (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_mach(1.4, 2), normal_shock_mach_f32(1.4, 2);

=head2 normal_shock_pressure_ratio / normal_shock_pressure_ratio_f32

Call: C<normal_shock_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_pressure_ratio(1.4, 2), normal_shock_pressure_ratio_f32(1.4, 2);

=head2 normal_shock_density_ratio / normal_shock_density_ratio_f32

Call: C<normal_shock_density_ratio($gamma, $mach)>. Returns one Perl number. The ratio rho2/rho1, the density after the shock over the density before it (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_density_ratio(1.4, 2), normal_shock_density_ratio_f32(1.4, 2);

=head2 normal_shock_temperature_ratio / normal_shock_temperature_ratio_f32

Call: C<normal_shock_temperature_ratio($gamma, $mach)>. Returns one Perl number. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_temperature_ratio(1.4, 2), normal_shock_temperature_ratio_f32(1.4, 2);

=head2 normal_shock_total_pressure_ratio / normal_shock_total_pressure_ratio_f32

Call: C<normal_shock_total_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_total_pressure_ratio(1.4, 2), normal_shock_total_pressure_ratio_f32(1.4, 2);

=head2 normal_shock_pitot_ratio / normal_shock_pitot_ratio_f32

Call: C<normal_shock_pitot_ratio($gamma, $mach)>. Returns one Perl number. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", normal_shock_pitot_ratio(1.4, 2), normal_shock_pitot_ratio_f32(1.4, 2);

=head2 normal_shock_mach_from_pressure_ratio / normal_shock_mach_from_pressure_ratio_f32

Call: C<normal_shock_mach_from_pressure_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number before the shock (no unit), at least 1. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", normal_shock_mach_from_pressure_ratio(1.4, 4.5), normal_shock_mach_from_pressure_ratio_f32(1.4, 4.5);

=head2 normal_shock_mach_from_density_ratio / normal_shock_mach_from_density_ratio_f32

Call: C<normal_shock_mach_from_density_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number before the shock (no unit), at least 1. C<ratio>: It is finite, at least 1 and below (gamma + 1) / (gamma - 1). Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio outside the range gives C<Error::NoValue>.

    printf "%.6f %.6f\n", normal_shock_mach_from_density_ratio(1.4, 2.6), normal_shock_mach_from_density_ratio_f32(1.4, 2.6);

=head2 normal_shock_mach_from_temperature_ratio / normal_shock_mach_from_temperature_ratio_f32

Call: C<normal_shock_mach_from_temperature_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number before the shock (no unit), at least 1. C<ratio>: It is finite and at least 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio below 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", normal_shock_mach_from_temperature_ratio(1.4, 1.6), normal_shock_mach_from_temperature_ratio_f32(1.4, 1.6);

=head2 normal_shock_mach_from_downstream_mach / normal_shock_mach_from_downstream_mach_f32

Call: C<normal_shock_mach_from_downstream_mach($gamma, $mach2)>. Returns one Perl number. The Mach number before the shock (no unit), at least 1. C<mach2>: It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. Errors: C<gamma> or C<mach2> is outside its allowed range (C<Error::InvalidInput>). A C<mach2> outside the interval gives C<Error::NoValue>.

    printf "%.6f %.6f\n", normal_shock_mach_from_downstream_mach(1.4, 0.5774), normal_shock_mach_from_downstream_mach_f32(1.4, 0.5774);

=head2 normal_shock_mach_from_total_pressure_ratio / normal_shock_mach_from_total_pressure_ratio_f32

Call: C<normal_shock_mach_from_total_pressure_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number before the shock (no unit), at least 1. C<ratio>: It is finite, above 0 and at most 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio of 0 or above 1 gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", normal_shock_mach_from_total_pressure_ratio(1.4, 0.72), normal_shock_mach_from_total_pressure_ratio_f32(1.4, 0.72);

=head2 oblique_shock_deflection / oblique_shock_deflection_f32

Call: C<oblique_shock_deflection($gamma, $mach, $beta)>. Returns one Perl number. The flow turning angle (radian). C<mach>: It is finite and at least 1. C<beta>: It is finite, greater than 0 and at most pi / 2. Errors: An input is outside its allowed range (C<Error::InvalidInput>). The shock angle is below the Mach angle, so no shock exists (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_deflection(1.4, 2, 0.6), oblique_shock_deflection_f32(1.4, 2, 0.6);

=head2 oblique_shock_downstream_mach / oblique_shock_downstream_mach_f32

Call: C<oblique_shock_downstream_mach($gamma, $mach, $beta)>. Returns one Perl number. The Mach number after the shock (no unit). C<mach>: It is finite and at least 1. C<beta>: It is finite, greater than 0 and at most pi / 2. Errors: An input is outside its allowed range (C<Error::InvalidInput>). The shock angle is below the Mach angle, so no shock exists (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_downstream_mach(1.4, 2, 0.6), oblique_shock_downstream_mach_f32(1.4, 2, 0.6);

=head2 oblique_shock_max_deflection / oblique_shock_max_deflection_f32

Call: C<oblique_shock_max_deflection($gamma, $mach)>. Returns one Perl number. The largest turning angle (radian). C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_max_deflection(1.4, 2), oblique_shock_max_deflection_f32(1.4, 2);

=head2 oblique_shock_max_deflection_wave_angle / oblique_shock_max_deflection_wave_angle_f32

Call: C<oblique_shock_max_deflection_wave_angle($gamma, $mach)>. Returns one Perl number. The shock angle (radian) at the largest turn. C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_max_deflection_wave_angle(1.4, 2), oblique_shock_max_deflection_wave_angle_f32(1.4, 2);

=head2 oblique_shock_sonic_wave_angle / oblique_shock_sonic_wave_angle_f32

Call: C<oblique_shock_sonic_wave_angle($gamma, $mach)>. Returns one Perl number. The shock angle (radian) at which the Mach number after the shock is 1. C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_sonic_wave_angle(1.4, 2), oblique_shock_sonic_wave_angle_f32(1.4, 2);

=head2 oblique_shock_sonic_deflection / oblique_shock_sonic_deflection_f32

Call: C<oblique_shock_sonic_deflection($gamma, $mach)>. Returns one Perl number. The turning angle (radian) at which the Mach number after the shock is 1. C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", oblique_shock_sonic_deflection(1.4, 2), oblique_shock_sonic_deflection_f32(1.4, 2);

=head2 oblique_shock_wave_angle / oblique_shock_wave_angle_f32

Call: C<oblique_shock_wave_angle($gamma, $mach, $theta, $branch)>. Returns one Perl number. The shock angle (radian) of the branch that you chose. C<mach>: It is finite and at least 1. C<theta>: It is finite and at least 0. Errors: C<gamma>, C<mach> or C<theta> is outside its allowed range (C<Error::InvalidInput>). C<theta> is above the largest turn, so the shock is detached (C<Error::NoValue>). The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", oblique_shock_wave_angle(1.4, 2, 0.1, 'weak'), oblique_shock_wave_angle_f32(1.4, 2, 0.1, 'weak');

=head2 prandtl_meyer_angle / prandtl_meyer_angle_f32

Call: C<prandtl_meyer_angle($gamma, $mach)>. Returns one Perl number. The Prandtl-Meyer angle (radian). It is 0 at Mach 1. C<mach>: It is finite and at least 1. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", prandtl_meyer_angle(1.4, 2), prandtl_meyer_angle_f32(1.4, 2);

=head2 prandtl_meyer_max_angle / prandtl_meyer_max_angle_f32

Call: C<prandtl_meyer_max_angle($gamma)>. Returns one Perl number. The limit angle (radian).  Errors: C<gamma> is outside its allowed range (C<Error::InvalidInput>). The result is not finite (C<Error::NoValue>).

    printf "%.6f %.6f\n", prandtl_meyer_max_angle(1.4), prandtl_meyer_max_angle_f32(1.4);

=head2 prandtl_meyer_mach / prandtl_meyer_mach_f32

Call: C<prandtl_meyer_mach($gamma, $nu)>. Returns one Perl number. The Mach number (no unit), at least 1. C<nu>: It is finite, at least 0 and below the limit angle. Errors: C<gamma> or C<nu> is outside its allowed range (C<Error::InvalidInput>). C<nu> is at or above the limit angle (C<Error::NoValue>). The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", prandtl_meyer_mach(1.4, 0.4), prandtl_meyer_mach_f32(1.4, 0.4);

=head2 expansion_fan_mach / expansion_fan_mach_f32

Call: C<expansion_fan_mach($gamma, $mach, $turn)>. Returns one Perl number. The Mach number after the corner (no unit). C<mach>: It is finite and at least 1. C<turn>: It is finite and at least 0. Errors: An input is outside its allowed range (C<Error::InvalidInput>). The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (C<Error::NoValue>). The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", expansion_fan_mach(1.4, 2, 0.1), expansion_fan_mach_f32(1.4, 2, 0.1);

=head2 mach_angle / mach_angle_f32

Call: C<mach_angle($mach)>. Returns one Perl number. The Mach angle (radian). It is pi / 2 at Mach 1. C<mach>: It is finite and at least 1. Errors: C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is not finite (C<Error::NoValue>).

    printf "%.6f %.6f\n", mach_angle(2), mach_angle_f32(2);

=head2 rayleigh_pressure_ratio / rayleigh_pressure_ratio_f32

Call: C<rayleigh_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_pressure_ratio(1.4, 2), rayleigh_pressure_ratio_f32(1.4, 2);

=head2 rayleigh_temperature_ratio / rayleigh_temperature_ratio_f32

Call: C<rayleigh_temperature_ratio($gamma, $mach)>. Returns one Perl number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_temperature_ratio(1.4, 2), rayleigh_temperature_ratio_f32(1.4, 2);

=head2 rayleigh_density_ratio / rayleigh_density_ratio_f32

Call: C<rayleigh_density_ratio($gamma, $mach)>. Returns one Perl number. The ratio rho/rho*, the density over the density at Mach 1 (no unit). C<mach>: It is finite and greater than 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_density_ratio(1.4, 2), rayleigh_density_ratio_f32(1.4, 2);

=head2 rayleigh_velocity_ratio / rayleigh_velocity_ratio_f32

Call: C<rayleigh_velocity_ratio($gamma, $mach)>. Returns one Perl number. The ratio u/u*, the speed over the speed at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_velocity_ratio(1.4, 2), rayleigh_velocity_ratio_f32(1.4, 2);

=head2 rayleigh_total_temperature_ratio / rayleigh_total_temperature_ratio_f32

Call: C<rayleigh_total_temperature_ratio($gamma, $mach)>. Returns one Perl number. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_total_temperature_ratio(1.4, 2), rayleigh_total_temperature_ratio_f32(1.4, 2);

=head2 rayleigh_total_pressure_ratio / rayleigh_total_pressure_ratio_f32

Call: C<rayleigh_total_pressure_ratio($gamma, $mach)>. Returns one Perl number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). C<mach>: It is finite and at least 0. Errors: C<gamma> or C<mach> is outside its allowed range (C<Error::InvalidInput>). The result is too large for the number type (C<Error::NoValue>).

    printf "%.6f %.6f\n", rayleigh_total_pressure_ratio(1.4, 2), rayleigh_total_pressure_ratio_f32(1.4, 2);

=head2 rayleigh_mach_from_total_temperature_ratio / rayleigh_mach_from_total_temperature_ratio_f32

Call: C<rayleigh_mach_from_total_temperature_ratio($gamma, $ratio, $regime)>. Returns one Perl number. The Mach number (no unit) on the branch that you chose. C<ratio>: The subsonic range is [0, 1]. The supersonic range is ((gamma^2 - 1) / gamma^2, 1]. Both branches give Mach 1 at ratio 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio outside the range of the branch gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", rayleigh_mach_from_total_temperature_ratio(1.4, 0.8, 'supersonic'), rayleigh_mach_from_total_temperature_ratio_f32(1.4, 0.8, 'supersonic');

=head2 rayleigh_mach_from_total_pressure_ratio / rayleigh_mach_from_total_pressure_ratio_f32

Call: C<rayleigh_mach_from_total_pressure_ratio($gamma, $ratio, $regime)>. Returns one Perl number. The Mach number (no unit) on the branch that you chose. C<ratio>: It is finite and at least 1. On the subsonic branch it cannot exceed rayleigh_total_pressure_ratio(gamma, 0). Both branches give Mach 1 at ratio 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio outside the range of the branch gives C<Error::NoValue>. The solver does not finish (C<Error::NoConvergence>).

    printf "%.6f %.6f\n", rayleigh_mach_from_total_pressure_ratio(1.4, 1.2, 'subsonic'), rayleigh_mach_from_total_pressure_ratio_f32(1.4, 1.2, 'subsonic');

=head2 rayleigh_mach_from_pressure_ratio / rayleigh_mach_from_pressure_ratio_f32

Call: C<rayleigh_mach_from_pressure_ratio($gamma, $ratio)>. Returns one Perl number. The Mach number (no unit). C<ratio>: It is finite, above 0 and below gamma + 1. Errors: C<gamma> or C<ratio> is outside its allowed range (C<Error::InvalidInput>). A ratio of 0 or at least gamma + 1 gives C<Error::NoValue>.

    printf "%.6f %.6f\n", rayleigh_mach_from_pressure_ratio(1.4, 0.5), rayleigh_mach_from_pressure_ratio_f32(1.4, 0.5);

=head1 ERRORS

A failed computation throws an object under C<Math::RiceMath::FluidCompressible::Error::>. All classes below inherit from L<Math::RiceMath::FluidCompressible::Error>. A wrong argument count instead dies with a plain Carp string before the C call.

C<InvalidInput>: An input is outside its allowed range. NaN and infinity are invalid inputs. C<NoValue>: No answer exists, or the answer is too large for the number type. C<NoConvergence>: The solver did not finish. C<NullPointer>: The C library received a null pointer. Normal Perl calls should not produce this error. C<Panic>: The C library caught an internal fault. C<UnknownError>: The C library returned a code that the binding does not know. C<LibraryNotFound>: The shared C library was not found. This can occur when you load the module. It has C<reason> and C<kind_name>, but no C<status> or detail fields.

Catch an error with C<eval>. Save C<$@> at once. Use C<ref> and C<< ->isa >> to test its class. Throw again any error that you do not handle.

All error objects have read accessors. Fields without a supplied value return C<undef>. C<status> is the encoded C error. C<kind> is its low eight bits. C<kind_name> is the C kind name. C<position> is the zero-based argument index, or -1 when no argument applies. C<field> names the core input at fault. C<reason> explains the failure. C<message> returns the text used when the object is converted to a string. C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return numbers only when the C detail marks them as set. Otherwise they return C<undef>. Each call owns its detail record. Later calls do not change earlier errors. C<new(%fields)> builds an error from key/value pairs. C<throw(%fields)> dies with that object. If C<message> is absent, the constructor joins the defined, non-empty C<kind_name>, C<field> and C<reason> with colons. See L<Math::RiceMath::FluidCompressible::Error>.

=head1 NUMBER TYPES AND ACCURACY

Numeric inputs and results are Perl numbers. A normal Perl build uses double-precision floats. Unsuffixed functions compute in f64. C<_f32> functions round each floating input to f32, compute in f32, and widen the result exactly to a Perl number. These results have about seven digits. C<regime> and C<branch> accept integers or the named strings under L</FUNCTIONS>. The binding does not supply arbitrary-precision integer or decimal arithmetic.

The validation report covers all 50 relations in f64 and f32. It compares results with mpmath at 70 digits, and with numpy and scipy. Its largest measured C<|result - reference| / (eps * scale)> is 127.9. This is a measurement, not an accuracy guarantee. Perl fixture tests match the Rust result bits in both precisions. There was no comparison with printed NACA Report 1135 tables or another gas-dynamics package. See L<https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json>.

=head1 SEE ALSO

L<Math::RiceMath::FluidCompressible::Error>, L<Math::RiceMath::FluidCompressible::FFI>, L<Math::RiceMath>, L<FFI::Platypus>, L<https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-fluid-compressible/issues>. View this module at L<https://metacpan.org/pod/Math::RiceMath::FluidCompressible>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0. See the distribution's LICENSE file for both licence texts. Author home page: L<https://justanyone.com>.

=cut
