package main;

use strict;
use warnings;
use Carp                              qw(croak);
use Math::RiceMath::FluidCompressible qw(
    isentropic_pressure_ratio normal_shock_mach oblique_shock_wave_angle
    fanno_friction_parameter_f32 rayleigh_total_temperature_ratio
);

printf "Isentropic p0/p: %.6f\n",       isentropic_pressure_ratio( 1.4, 2 );
printf "Normal shock M2: %.6f\n",       normal_shock_mach( 1.4, 2 );
printf "Weak shock beta (rad): %.6f\n", oblique_shock_wave_angle( 1.4, 2, 0.1, 'weak' );
printf "Fanno 4fL*/D (f32): %.6f\n",    fanno_friction_parameter_f32( 1.4, 2 );
printf "Rayleigh T0/T0*: %.6f\n",       rayleigh_total_temperature_ratio( 1.4, 2 );

my $success = eval { isentropic_pressure_ratio( 0.5, 2 ); 1 };
if ( !$success ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::FluidCompressible::Error::InvalidInput') ) {
        printf "Caught InvalidInput: %s at argument %d\n", $error->field, $error->position;
    }
    else {
        croak $error;
    }
}

1;
