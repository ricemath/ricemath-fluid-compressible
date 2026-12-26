# Math::RiceMath::FluidCompressible, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

The Perl distribution `Math::RiceMath::FluidCompressible` gives you all 50 functions, each in a double-precision
form (f64) and in a single-precision form (f32). It calls the C library of this project, so the answers are the
same as the answers of the Rust library.

## Install

The Perl module is not on CPAN yet. Until then, build it from the source (see "Build from a checkout" below). Run these commands from the repository root:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
export PERL5LIB="$PWD/perl/lib"
export RICEMATH_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

### Install from CPAN

When the package is on CPAN, this command installs it:

```sh
cpanm Math::RiceMath::FluidCompressible
```

`cpanm` installs the C library through the dist `Alien::RiceMath`, which is a prerequisite. The loader takes from it only the file of this module. If `Alien::RiceMath` is not installed, get the library by hand:

1. Download the prebuilt C library from the releases page: <https://github.com/ricemath/ricemath-fluid-compressible/releases>.
2. Put the file on your system. Or install it in a system directory.
3. Set `RICEMATH_COMPRESSIBLE_LIB` to the full path of the file before you load the module:

```sh
export RICEMATH_COMPRESSIBLE_LIB=/path/to/libricemath_fluid_compressible_capi.so
```

### Build from a checkout

This distribution is in this repository. You build it from a checkout.

- **Perl:** version 5.20 or later.
- **Perl module:** FFI::Platypus 2.00 or later. It is the only runtime dependency. The tests use Test2::V0.
- **Platforms:** Linux (the loader looks for `.so`) and macOS (it looks for `.dylib`). The tests of this repository run on Linux.
- **Tool:** a Rust toolchain, to build the C library.

From the repository root, build the C library and run a program:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
perl -Iperl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_fluid_compressible_capi.so` under the checkout (`.dylib` on macOS).
To use another file, set the variable `RICEMATH_FLUID_COMPRESSIBLE_LIB` to its full path before you load the module:

```sh
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

The file must exist. If it does not, the module does not fall back to the default path. The module loads the library once.
A change of the variable after the load has no effect. If the module cannot find the library, it throws `Error::LibraryNotFound`.
`$Math::RiceMath::FluidCompressible::VERSION` is the version of the binding (0.1.2).

To install the Perl files, run `perl Makefile.PL`, `make` and `make install` inside `perl/`. The installed copy does not
contain the C library. Set `RICEMATH_FLUID_COMPRESSIBLE_LIB` for it.

The import line names each function you want. The module exports nothing by default:

```sh
use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio normal_shock_mach);
```

## Quick start

A program that gets a result:

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio);

printf "p0/p at Mach 2: %.6f\n", isentropic_pressure_ratio( 1.4, 2 );
```

```text
p0/p at Mach 2: 7.824449
```

A program that shows an error. A function that cannot give an answer throws an error object. Catch it with `eval`,
save `$@` at once, and read its fields:

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio);

my $ok = eval { isentropic_pressure_ratio( 0.5, 2 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "class:     %s\n", ref $error;
    printf "field:     %s\n", $error->field;
    printf "position:  %d\n", $error->position;
}
```

```text
class:     Math::RiceMath::FluidCompressible::Error::InvalidInput
field:     gamma
position:  0
```

A longer program, with five calls (one with a branch choice, one in f32) and a caught error. The file is
[perl/examples/example.pl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/perl/examples/example.pl):

```perl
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
```

<!-- expected output of perl/examples/example.pl -->
```text
Isentropic p0/p: 7.824449
Normal shock M2: 0.577350
Weak shock beta (rad): 0.610587
Fanno 4fL*/D (f32): 0.304997
Rayleigh T0/T0*: 0.793388
Caught InvalidInput: gamma at argument 0
```

## Functions

All functions are free functions. Arguments are positional, and the module checks their count before the call.
Each function returns one Perl number or throws an error object.

- A name that ends in `_f32` rounds its floating inputs to f32, computes in f32 and widens the result exactly to a Perl number.
  Use a Perl built with double-precision numbers if you want to compare bits.
- Mach numbers, gamma and ratios have no unit. All angles are in radians.
- `gamma` is the ratio of specific heats. It must be finite and greater than 1.
- A star (for example `T*`) marks the sonic state of the same Fanno or Rayleigh flow. Index 0 marks the stagnation state.
- In a shock ratio, 1 is upstream and 2 is downstream.
- The Fanno friction parameter uses the Fanning friction factor f. The Darcy factor is 4 f.
- For `regime`, pass 0 or `'subsonic'`, or 1 or `'supersonic'`. For `branch`, pass 0 or `'weak'`, or 1 or `'strong'`.
  The names do not depend on case. You choose the branch.
- A `ratio` or `value` input is the result of the matching forward function.

Index of the functions:

- [`isentropic_temperature_ratio`](#isentropic_temperature_ratio) and `isentropic_temperature_ratio_f32`
- [`isentropic_pressure_ratio`](#isentropic_pressure_ratio) and `isentropic_pressure_ratio_f32`
- [`isentropic_density_ratio`](#isentropic_density_ratio) and `isentropic_density_ratio_f32`
- [`isentropic_area_ratio`](#isentropic_area_ratio) and `isentropic_area_ratio_f32`
- [`fanno_temperature_ratio`](#fanno_temperature_ratio) and `fanno_temperature_ratio_f32`
- [`fanno_pressure_ratio`](#fanno_pressure_ratio) and `fanno_pressure_ratio_f32`
- [`fanno_density_ratio`](#fanno_density_ratio) and `fanno_density_ratio_f32`
- [`fanno_velocity_ratio`](#fanno_velocity_ratio) and `fanno_velocity_ratio_f32`
- [`fanno_total_pressure_ratio`](#fanno_total_pressure_ratio) and `fanno_total_pressure_ratio_f32`
- [`fanno_friction_parameter`](#fanno_friction_parameter) and `fanno_friction_parameter_f32`
- [`fanno_mach_from_friction_parameter`](#fanno_mach_from_friction_parameter) and `fanno_mach_from_friction_parameter_f32`
- [`fanno_mach_from_total_pressure_ratio`](#fanno_mach_from_total_pressure_ratio) and `fanno_mach_from_total_pressure_ratio_f32`
- [`fanno_mach_from_temperature_ratio`](#fanno_mach_from_temperature_ratio) and `fanno_mach_from_temperature_ratio_f32`
- [`fanno_mach_from_pressure_ratio`](#fanno_mach_from_pressure_ratio) and `fanno_mach_from_pressure_ratio_f32`
- [`isentropic_mach_from_temperature_ratio`](#isentropic_mach_from_temperature_ratio) and `isentropic_mach_from_temperature_ratio_f32`
- [`isentropic_mach_from_pressure_ratio`](#isentropic_mach_from_pressure_ratio) and `isentropic_mach_from_pressure_ratio_f32`
- [`isentropic_mach_from_density_ratio`](#isentropic_mach_from_density_ratio) and `isentropic_mach_from_density_ratio_f32`
- [`isentropic_mach_from_area_ratio`](#isentropic_mach_from_area_ratio) and `isentropic_mach_from_area_ratio_f32`
- [`normal_shock_mach`](#normal_shock_mach) and `normal_shock_mach_f32`
- [`normal_shock_pressure_ratio`](#normal_shock_pressure_ratio) and `normal_shock_pressure_ratio_f32`
- [`normal_shock_density_ratio`](#normal_shock_density_ratio) and `normal_shock_density_ratio_f32`
- [`normal_shock_temperature_ratio`](#normal_shock_temperature_ratio) and `normal_shock_temperature_ratio_f32`
- [`normal_shock_total_pressure_ratio`](#normal_shock_total_pressure_ratio) and `normal_shock_total_pressure_ratio_f32`
- [`normal_shock_pitot_ratio`](#normal_shock_pitot_ratio) and `normal_shock_pitot_ratio_f32`
- [`normal_shock_mach_from_pressure_ratio`](#normal_shock_mach_from_pressure_ratio) and `normal_shock_mach_from_pressure_ratio_f32`
- [`normal_shock_mach_from_density_ratio`](#normal_shock_mach_from_density_ratio) and `normal_shock_mach_from_density_ratio_f32`
- [`normal_shock_mach_from_temperature_ratio`](#normal_shock_mach_from_temperature_ratio) and `normal_shock_mach_from_temperature_ratio_f32`
- [`normal_shock_mach_from_downstream_mach`](#normal_shock_mach_from_downstream_mach) and `normal_shock_mach_from_downstream_mach_f32`
- [`normal_shock_mach_from_total_pressure_ratio`](#normal_shock_mach_from_total_pressure_ratio) and `normal_shock_mach_from_total_pressure_ratio_f32`
- [`oblique_shock_deflection`](#oblique_shock_deflection) and `oblique_shock_deflection_f32`
- [`oblique_shock_downstream_mach`](#oblique_shock_downstream_mach) and `oblique_shock_downstream_mach_f32`
- [`oblique_shock_max_deflection`](#oblique_shock_max_deflection) and `oblique_shock_max_deflection_f32`
- [`oblique_shock_max_deflection_wave_angle`](#oblique_shock_max_deflection_wave_angle) and `oblique_shock_max_deflection_wave_angle_f32`
- [`oblique_shock_sonic_wave_angle`](#oblique_shock_sonic_wave_angle) and `oblique_shock_sonic_wave_angle_f32`
- [`oblique_shock_sonic_deflection`](#oblique_shock_sonic_deflection) and `oblique_shock_sonic_deflection_f32`
- [`oblique_shock_wave_angle`](#oblique_shock_wave_angle) and `oblique_shock_wave_angle_f32`
- [`prandtl_meyer_angle`](#prandtl_meyer_angle) and `prandtl_meyer_angle_f32`
- [`prandtl_meyer_max_angle`](#prandtl_meyer_max_angle) and `prandtl_meyer_max_angle_f32`
- [`prandtl_meyer_mach`](#prandtl_meyer_mach) and `prandtl_meyer_mach_f32`
- [`expansion_fan_mach`](#expansion_fan_mach) and `expansion_fan_mach_f32`
- [`mach_angle`](#mach_angle) and `mach_angle_f32`
- [`conical_shock_flow_taylor_maccoll`](#conical_shock_flow_taylor_maccoll) and `conical_shock_flow_taylor_maccoll_f32`
- [`conical_shock_max_cone_angle_taylor_maccoll`](#conical_shock_max_cone_angle_taylor_maccoll) and `conical_shock_max_cone_angle_taylor_maccoll_f32`
- [`conical_shock_wave_angle_taylor_maccoll`](#conical_shock_wave_angle_taylor_maccoll) and `conical_shock_wave_angle_taylor_maccoll_f32`
- [`shock_polar_velocity`](#shock_polar_velocity) and `shock_polar_velocity_f32`
- [`shock_polar_pressure`](#shock_polar_pressure) and `shock_polar_pressure_f32`
- [`oblique_shock_regular_reflection`](#oblique_shock_regular_reflection) and `oblique_shock_regular_reflection_f32`
- [`end_wall_reflected_shock_pressure_ratio`](#end_wall_reflected_shock_pressure_ratio) and `end_wall_reflected_shock_pressure_ratio_f32`
- [`vibrational_gamma`](#vibrational_gamma) and `vibrational_gamma_f32`
- [`vibrational_isentropic_mach`](#vibrational_isentropic_mach) and `vibrational_isentropic_mach_f32`
- [`vibrational_isentropic_pressure_ratio`](#vibrational_isentropic_pressure_ratio) and `vibrational_isentropic_pressure_ratio_f32`
- [`vibrational_normal_shock`](#vibrational_normal_shock) and `vibrational_normal_shock_f32`
- [`rayleigh_pressure_ratio`](#rayleigh_pressure_ratio) and `rayleigh_pressure_ratio_f32`
- [`rayleigh_temperature_ratio`](#rayleigh_temperature_ratio) and `rayleigh_temperature_ratio_f32`
- [`rayleigh_density_ratio`](#rayleigh_density_ratio) and `rayleigh_density_ratio_f32`
- [`rayleigh_velocity_ratio`](#rayleigh_velocity_ratio) and `rayleigh_velocity_ratio_f32`
- [`rayleigh_total_temperature_ratio`](#rayleigh_total_temperature_ratio) and `rayleigh_total_temperature_ratio_f32`
- [`rayleigh_total_pressure_ratio`](#rayleigh_total_pressure_ratio) and `rayleigh_total_pressure_ratio_f32`
- [`rayleigh_mach_from_total_temperature_ratio`](#rayleigh_mach_from_total_temperature_ratio) and `rayleigh_mach_from_total_temperature_ratio_f32`
- [`rayleigh_mach_from_total_pressure_ratio`](#rayleigh_mach_from_total_pressure_ratio) and `rayleigh_mach_from_total_pressure_ratio_f32`
- [`rayleigh_mach_from_pressure_ratio`](#rayleigh_mach_from_pressure_ratio) and `rayleigh_mach_from_pressure_ratio_f32`

### `isentropic_temperature_ratio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

- **Call:** `isentropic_temperature_ratio($gamma, $mach)`. Single precision: `isentropic_temperature_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio T0/T, the stagnation temperature over the local temperature (no unit). `isentropic_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_temperature_ratio isentropic_temperature_ratio_f32);

printf "f64: %.6f\n", isentropic_temperature_ratio(1.4, 2);
printf "f32: %.6f\n", isentropic_temperature_ratio_f32(1.4, 2);
```

```text
f64: 1.800000
f32: 1.800000
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_pressure_ratio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

- **Call:** `isentropic_pressure_ratio($gamma, $mach)`. Single precision: `isentropic_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio p0/p, the stagnation pressure over the local pressure (no unit). `isentropic_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_pressure_ratio isentropic_pressure_ratio_f32);

printf "f64: %.6f\n", isentropic_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", isentropic_pressure_ratio_f32(1.4, 2);
```

```text
f64: 7.824449
f32: 7.824450
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_density_ratio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

- **Call:** `isentropic_density_ratio($gamma, $mach)`. Single precision: `isentropic_density_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio rho0/rho, the stagnation density over the local density (no unit). `isentropic_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_density_ratio isentropic_density_ratio_f32);

printf "f64: %.6f\n", isentropic_density_ratio(1.4, 2);
printf "f32: %.6f\n", isentropic_density_ratio_f32(1.4, 2);
```

```text
f64: 4.346916
f32: 4.346916
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_area_ratio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

- **Call:** `isentropic_area_ratio($gamma, $mach)`. Single precision: `isentropic_area_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio A/A*, the flow area over the throat area (no unit). `isentropic_area_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_area_ratio isentropic_area_ratio_f32);

printf "f64: %.6f\n", isentropic_area_ratio(1.4, 2);
printf "f32: %.6f\n", isentropic_area_ratio_f32(1.4, 2);
```

```text
f64: 1.687500
f32: 1.687500
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_temperature_ratio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

- **Call:** `fanno_temperature_ratio($gamma, $mach)`. Single precision: `fanno_temperature_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). `fanno_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_temperature_ratio fanno_temperature_ratio_f32);

printf "f64: %.6f\n", fanno_temperature_ratio(1.4, 2);
printf "f32: %.6f\n", fanno_temperature_ratio_f32(1.4, 2);
```

```text
f64: 0.666667
f32: 0.666667
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

- **Call:** `fanno_pressure_ratio($gamma, $mach)`. Single precision: `fanno_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). `fanno_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_pressure_ratio fanno_pressure_ratio_f32);

printf "f64: %.6f\n", fanno_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", fanno_pressure_ratio_f32(1.4, 2);
```

```text
f64: 0.408248
f32: 0.408248
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

- **Call:** `fanno_density_ratio($gamma, $mach)`. Single precision: `fanno_density_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio rho/rho*, the density over the density at Mach 1 (no unit). `fanno_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_density_ratio fanno_density_ratio_f32);

printf "f64: %.6f\n", fanno_density_ratio(1.4, 2);
printf "f32: %.6f\n", fanno_density_ratio_f32(1.4, 2);
```

```text
f64: 0.612372
f32: 0.612372
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

- **Call:** `fanno_velocity_ratio($gamma, $mach)`. Single precision: `fanno_velocity_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio u/u*, the speed over the speed at Mach 1 (no unit). `fanno_velocity_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_velocity_ratio fanno_velocity_ratio_f32);

printf "f64: %.6f\n", fanno_velocity_ratio(1.4, 2);
printf "f32: %.6f\n", fanno_velocity_ratio_f32(1.4, 2);
```

```text
f64: 1.632993
f32: 1.632993
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

- **Call:** `fanno_total_pressure_ratio($gamma, $mach)`. Single precision: `fanno_total_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). `fanno_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_total_pressure_ratio fanno_total_pressure_ratio_f32);

printf "f64: %.6f\n", fanno_total_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", fanno_total_pressure_ratio_f32(1.4, 2);
```

```text
f64: 1.687500
f32: 1.687500
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_friction_parameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

- **Call:** `fanno_friction_parameter($gamma, $mach)`. Single precision: `fanno_friction_parameter_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit). `fanno_friction_parameter_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_friction_parameter fanno_friction_parameter_f32);

printf "f64: %.6f\n", fanno_friction_parameter(1.4, 2);
printf "f32: %.6f\n", fanno_friction_parameter_f32(1.4, 2);
```

```text
f64: 0.304997
f32: 0.304997
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_mach_from_friction_parameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `fanno_mach_from_friction_parameter($gamma, $value, $regime)`. Single precision: `fanno_mach_from_friction_parameter_f32($gamma, $value, $regime)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `value` | number | none | the friction parameter. | It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma. |
  | `regime` | string or integer | none | Which of the two possible answers you want. | `'subsonic'` or 0; `'supersonic'` or 1. Case does not matter. |

- **Result:** one Perl number. The Mach number (no unit) on the branch that you chose. `fanno_mach_from_friction_parameter_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or the input value is outside its allowed range (`Error::InvalidInput`). A supersonic value at or above the limit gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_mach_from_friction_parameter fanno_mach_from_friction_parameter_f32);

printf "f64: %.6f\n", fanno_mach_from_friction_parameter(1.4, 0.3, 'subsonic');
printf "f32: %.6f\n", fanno_mach_from_friction_parameter_f32(1.4, 0.3, 'subsonic');
```

```text
f64: 0.659170
f32: 0.659170
```

- **Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fanno_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `fanno_mach_from_total_pressure_ratio($gamma, $ratio, $regime)`. Single precision: `fanno_mach_from_total_pressure_ratio_f32($gamma, $ratio, $regime)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 1. |
  | `regime` | string or integer | none | Which of the two possible answers you want. | `'subsonic'` or 0; `'supersonic'` or 1. Case does not matter. |

- **Result:** one Perl number. The Mach number (no unit) on the branch that you chose. `fanno_mach_from_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_mach_from_total_pressure_ratio fanno_mach_from_total_pressure_ratio_f32);

printf "f64: %.6f\n", fanno_mach_from_total_pressure_ratio(1.4, 1.5, 'subsonic');
printf "f32: %.6f\n", fanno_mach_from_total_pressure_ratio_f32(1.4, 1.5, 'subsonic');
```

```text
f64: 0.430262
f32: 0.430262
```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `fanno_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

- **Call:** `fanno_mach_from_temperature_ratio($gamma, $ratio)`. Single precision: `fanno_mach_from_temperature_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | T/T*, the temperature over that at Mach 1. | It is finite, above 0 and below (gamma + 1) / 2. |

- **Result:** one Perl number. The Mach number (no unit). `fanno_mach_from_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above (gamma + 1) / 2 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_mach_from_temperature_ratio fanno_mach_from_temperature_ratio_f32);

printf "f64: %.6f\n", fanno_mach_from_temperature_ratio(1.4, 1.1);
printf "f32: %.6f\n", fanno_mach_from_temperature_ratio_f32(1.4, 1.1);
```

```text
f64: 0.674200
f32: 0.674200
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `fanno_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `fanno_mach_from_pressure_ratio($gamma, $ratio)`. Single precision: `fanno_mach_from_pressure_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p/p*, the pressure over that at Mach 1. | It is finite and above 0. |

- **Result:** one Perl number. The Mach number (no unit). `fanno_mach_from_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(fanno_mach_from_pressure_ratio fanno_mach_from_pressure_ratio_f32);

printf "f64: %.6f\n", fanno_mach_from_pressure_ratio(1.4, 1.5);
printf "f32: %.6f\n", fanno_mach_from_pressure_ratio_f32(1.4, 1.5);
```

```text
f64: 0.697194
f32: 0.697194
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

- **Call:** `isentropic_mach_from_temperature_ratio($gamma, $ratio)`. Single precision: `isentropic_mach_from_temperature_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | T0/T, the stagnation temperature over the local temperature. | It is finite and at least 1. |

- **Result:** one Perl number. The Mach number (no unit), at least 0. `isentropic_mach_from_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_mach_from_temperature_ratio isentropic_mach_from_temperature_ratio_f32);

printf "f64: %.6f\n", isentropic_mach_from_temperature_ratio(1.4, 1.8);
printf "f32: %.6f\n", isentropic_mach_from_temperature_ratio_f32(1.4, 1.8);
```

```text
f64: 2.000000
f32: 2.000000
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `isentropic_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

- **Call:** `isentropic_mach_from_pressure_ratio($gamma, $ratio)`. Single precision: `isentropic_mach_from_pressure_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p0/p, the stagnation pressure over the local pressure. | It is finite and at least 1. |

- **Result:** one Perl number. The Mach number (no unit), at least 0. `isentropic_mach_from_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_mach_from_pressure_ratio isentropic_mach_from_pressure_ratio_f32);

printf "f64: %.6f\n", isentropic_mach_from_pressure_ratio(1.4, 7.8);
printf "f32: %.6f\n", isentropic_mach_from_pressure_ratio_f32(1.4, 7.8);
```

```text
f64: 1.997988
f32: 1.997988
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_density_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

- **Call:** `isentropic_mach_from_density_ratio($gamma, $ratio)`. Single precision: `isentropic_mach_from_density_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | rho0/rho, the stagnation density over the local density. | It is finite and at least 1. |

- **Result:** one Perl number. The Mach number (no unit), at least 0. `isentropic_mach_from_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_mach_from_density_ratio isentropic_mach_from_density_ratio_f32);

printf "f64: %.6f\n", isentropic_mach_from_density_ratio(1.4, 4.3);
printf "f32: %.6f\n", isentropic_mach_from_density_ratio_f32(1.4, 4.3);
```

```text
f64: 1.990231
f32: 1.990231
```

- **Method:** Inverts the closed formula of the density ratio.

### `isentropic_mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

- **Call:** `isentropic_mach_from_area_ratio($gamma, $ratio, $regime)`. Single precision: `isentropic_mach_from_area_ratio_f32($gamma, $ratio, $regime)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | A/A*, the flow area over the throat area. | It is finite and at least 1. |
  | `regime` | string or integer | none | Which of the two possible answers you want. | `'subsonic'` or 0; `'supersonic'` or 1. Case does not matter. |

- **Result:** one Perl number. The Mach number (no unit) on the branch that you chose. `isentropic_mach_from_area_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(isentropic_mach_from_area_ratio isentropic_mach_from_area_ratio_f32);

printf "f64: %.6f\n", isentropic_mach_from_area_ratio(1.4, 1.6875, 'supersonic');
printf "f32: %.6f\n", isentropic_mach_from_area_ratio_f32(1.4, 1.6875, 'supersonic');
```

```text
f64: 2.000000
f32: 2.000000
```

- **Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normal_shock_mach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

- **Call:** `normal_shock_mach($gamma, $mach)`. Single precision: `normal_shock_mach_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio the Mach number after the shock (no unit). `normal_shock_mach_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach normal_shock_mach_f32);

printf "f64: %.6f\n", normal_shock_mach(1.4, 2);
printf "f32: %.6f\n", normal_shock_mach_f32(1.4, 2);
```

```text
f64: 0.577350
f32: 0.577350
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_pressure_ratio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

- **Call:** `normal_shock_pressure_ratio($gamma, $mach)`. Single precision: `normal_shock_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit). `normal_shock_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_pressure_ratio normal_shock_pressure_ratio_f32);

printf "f64: %.6f\n", normal_shock_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", normal_shock_pressure_ratio_f32(1.4, 2);
```

```text
f64: 4.500000
f32: 4.500000
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_density_ratio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

- **Call:** `normal_shock_density_ratio($gamma, $mach)`. Single precision: `normal_shock_density_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio rho2/rho1, the density after the shock over the density before it (no unit). `normal_shock_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_density_ratio normal_shock_density_ratio_f32);

printf "f64: %.6f\n", normal_shock_density_ratio(1.4, 2);
printf "f32: %.6f\n", normal_shock_density_ratio_f32(1.4, 2);
```

```text
f64: 2.666667
f32: 2.666667
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_temperature_ratio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

- **Call:** `normal_shock_temperature_ratio($gamma, $mach)`. Single precision: `normal_shock_temperature_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit). `normal_shock_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_temperature_ratio normal_shock_temperature_ratio_f32);

printf "f64: %.6f\n", normal_shock_temperature_ratio(1.4, 2);
printf "f32: %.6f\n", normal_shock_temperature_ratio_f32(1.4, 2);
```

```text
f64: 1.687500
f32: 1.687500
```

- **Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normal_shock_total_pressure_ratio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

- **Call:** `normal_shock_total_pressure_ratio($gamma, $mach)`. Single precision: `normal_shock_total_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit). `normal_shock_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_total_pressure_ratio normal_shock_total_pressure_ratio_f32);

printf "f64: %.6f\n", normal_shock_total_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", normal_shock_total_pressure_ratio_f32(1.4, 2);
```

```text
f64: 0.720874
f32: 0.720874
```

- **Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normal_shock_pitot_ratio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

- **Call:** `normal_shock_pitot_ratio($gamma, $mach)`. Single precision: `normal_shock_pitot_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** one Perl number. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit). `normal_shock_pitot_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_pitot_ratio normal_shock_pitot_ratio_f32);

printf "f64: %.6f\n", normal_shock_pitot_ratio(1.4, 2);
printf "f32: %.6f\n", normal_shock_pitot_ratio_f32(1.4, 2);
```

```text
f64: 5.640441
f32: 5.640441
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_mach_from_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

- **Call:** `normal_shock_mach_from_pressure_ratio($gamma, $ratio)`. Single precision: `normal_shock_mach_from_pressure_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p2/p1, the pressure after the shock over that before it. | It is finite and at least 1. |

- **Result:** one Perl number. The Mach number before the shock (no unit), at least 1. `normal_shock_mach_from_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach_from_pressure_ratio normal_shock_mach_from_pressure_ratio_f32);

printf "f64: %.6f\n", normal_shock_mach_from_pressure_ratio(1.4, 4.5);
printf "f32: %.6f\n", normal_shock_mach_from_pressure_ratio_f32(1.4, 4.5);
```

```text
f64: 2.000000
f32: 2.000000
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `normal_shock_mach_from_density_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

- **Call:** `normal_shock_mach_from_density_ratio($gamma, $ratio)`. Single precision: `normal_shock_mach_from_density_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | rho2/rho1, the density after the shock over that before it. | It is finite, at least 1 and below (gamma + 1) / (gamma - 1). |

- **Result:** one Perl number. The Mach number before the shock (no unit), at least 1. `normal_shock_mach_from_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach_from_density_ratio normal_shock_mach_from_density_ratio_f32);

printf "f64: %.6f\n", normal_shock_mach_from_density_ratio(1.4, 2.6);
printf "f32: %.6f\n", normal_shock_mach_from_density_ratio_f32(1.4, 2.6);
```

```text
f64: 1.955385
f32: 1.955384
```

- **Method:** Inverts the closed formula of the density ratio.

### `normal_shock_mach_from_temperature_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

- **Call:** `normal_shock_mach_from_temperature_ratio($gamma, $ratio)`. Single precision: `normal_shock_mach_from_temperature_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | T2/T1, the temperature after the shock over that before it (absolute temperatures). | It is finite and at least 1. |

- **Result:** one Perl number. The Mach number before the shock (no unit), at least 1. `normal_shock_mach_from_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach_from_temperature_ratio normal_shock_mach_from_temperature_ratio_f32);

printf "f64: %.6f\n", normal_shock_mach_from_temperature_ratio(1.4, 1.6);
printf "f32: %.6f\n", normal_shock_mach_from_temperature_ratio_f32(1.4, 1.6);
```

```text
f64: 1.889822
f32: 1.889823
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `normal_shock_mach_from_downstream_mach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

- **Call:** `normal_shock_mach_from_downstream_mach($gamma, $mach2)`. Single precision: `normal_shock_mach_from_downstream_mach_f32($gamma, $mach2)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach2` | number | none | the Mach number after the shock. | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. |

- **Result:** one Perl number. The Mach number before the shock (no unit), at least 1. `normal_shock_mach_from_downstream_mach_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach2` is outside its allowed range (`Error::InvalidInput`). A `mach2` outside the interval gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach_from_downstream_mach normal_shock_mach_from_downstream_mach_f32);

printf "f64: %.6f\n", normal_shock_mach_from_downstream_mach(1.4, 0.5774);
printf "f32: %.6f\n", normal_shock_mach_from_downstream_mach_f32(1.4, 0.5774);
```

```text
f64: 1.999709
f32: 1.999709
```

- **Method:** Inverts the closed formula of the downstream Mach number.

### `normal_shock_mach_from_total_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

- **Call:** `normal_shock_mach_from_total_pressure_ratio($gamma, $ratio)`. Single precision: `normal_shock_mach_from_total_pressure_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p02/p01, the stagnation pressure after the shock over that before it. | It is finite, above 0 and at most 1. |

- **Result:** one Perl number. The Mach number before the shock (no unit), at least 1. `normal_shock_mach_from_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above 1 gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(normal_shock_mach_from_total_pressure_ratio normal_shock_mach_from_total_pressure_ratio_f32);

printf "f64: %.6f\n", normal_shock_mach_from_total_pressure_ratio(1.4, 0.72);
printf "f32: %.6f\n", normal_shock_mach_from_total_pressure_ratio_f32(1.4, 0.72);
```

```text
f64: 2.001870
f32: 2.001870
```

- **Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `oblique_shock_deflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

- **Call:** `oblique_shock_deflection($gamma, $mach, $beta)`. Single precision: `oblique_shock_deflection_f32($gamma, $mach, $beta)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `beta` | number | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

- **Result:** one Perl number. The flow turning angle (radian). `oblique_shock_deflection_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_deflection oblique_shock_deflection_f32);

printf "f64: %.6f\n", oblique_shock_deflection(1.4, 2, 0.6);
printf "f32: %.6f\n", oblique_shock_deflection_f32(1.4, 2, 0.6);
```

```text
f64: 0.088697
f32: 0.088697
```

- **Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `oblique_shock_downstream_mach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

- **Call:** `oblique_shock_downstream_mach($gamma, $mach, $beta)`. Single precision: `oblique_shock_downstream_mach_f32($gamma, $mach, $beta)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `beta` | number | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

- **Result:** one Perl number. The Mach number after the shock (no unit). `oblique_shock_downstream_mach_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_downstream_mach oblique_shock_downstream_mach_f32);

printf "f64: %.6f\n", oblique_shock_downstream_mach(1.4, 2, 0.6);
printf "f32: %.6f\n", oblique_shock_downstream_mach_f32(1.4, 2, 0.6);
```

```text
f64: 1.818337
f32: 1.818337
```

- **Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `oblique_shock_max_deflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

- **Call:** `oblique_shock_max_deflection($gamma, $mach)`. Single precision: `oblique_shock_max_deflection_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The largest turning angle (radian). `oblique_shock_max_deflection_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_max_deflection oblique_shock_max_deflection_f32);

printf "f64: %.6f\n", oblique_shock_max_deflection(1.4, 2);
printf "f32: %.6f\n", oblique_shock_max_deflection_f32(1.4, 2);
```

```text
f64: 0.400964
f32: 0.400964
```

- **Method:** Closed formula for the maximum of the turning angle.

### `oblique_shock_max_deflection_wave_angle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

- **Call:** `oblique_shock_max_deflection_wave_angle($gamma, $mach)`. Single precision: `oblique_shock_max_deflection_wave_angle_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The shock angle (radian) at the largest turn. `oblique_shock_max_deflection_wave_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_max_deflection_wave_angle oblique_shock_max_deflection_wave_angle_f32);

printf "f64: %.6f\n", oblique_shock_max_deflection_wave_angle(1.4, 2);
printf "f32: %.6f\n", oblique_shock_max_deflection_wave_angle_f32(1.4, 2);
```

```text
f64: 1.128687
f32: 1.128687
```

- **Method:** Closed formula for the shock angle at the maximum turn.

### `oblique_shock_sonic_wave_angle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

- **Call:** `oblique_shock_sonic_wave_angle($gamma, $mach)`. Single precision: `oblique_shock_sonic_wave_angle_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The shock angle (radian) at which the Mach number after the shock is 1. `oblique_shock_sonic_wave_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_sonic_wave_angle oblique_shock_sonic_wave_angle_f32);

printf "f64: %.6f\n", oblique_shock_sonic_wave_angle(1.4, 2);
printf "f32: %.6f\n", oblique_shock_sonic_wave_angle_f32(1.4, 2);
```

```text
f64: 1.073122
f32: 1.073122
```

- **Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `oblique_shock_sonic_deflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

- **Call:** `oblique_shock_sonic_deflection($gamma, $mach)`. Single precision: `oblique_shock_sonic_deflection_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The turning angle (radian) at which the Mach number after the shock is 1. `oblique_shock_sonic_deflection_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_sonic_deflection oblique_shock_sonic_deflection_f32);

printf "f64: %.6f\n", oblique_shock_sonic_deflection(1.4, 2);
printf "f32: %.6f\n", oblique_shock_sonic_deflection_f32(1.4, 2);
```

```text
f64: 0.396294
f32: 0.396294
```

- **Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `oblique_shock_wave_angle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

- **Call:** `oblique_shock_wave_angle($gamma, $mach, $theta, $branch)`. Single precision: `oblique_shock_wave_angle_f32($gamma, $mach, $theta, $branch)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `theta` | number | radian | the angle by which the flow turns. | It is finite and at least 0. |
  | `branch` | string or integer | none | Which of the two possible shocks you want. | `'weak'` or 0; `'strong'` or 1. Case does not matter. |

- **Result:** one Perl number. The shock angle (radian) of the branch that you chose. `oblique_shock_wave_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma`, `mach` or `theta` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - `theta` is above the largest turn, so the shock is detached (`Error::NoValue`). Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(oblique_shock_wave_angle oblique_shock_wave_angle_f32);

printf "f64: %.6f\n", oblique_shock_wave_angle(1.4, 2, 0.1, 'weak');
printf "f32: %.6f\n", oblique_shock_wave_angle_f32(1.4, 2, 0.1, 'weak');
```

```text
f64: 0.610587
f32: 0.610587
```

- **Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `prandtl_meyer_angle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

- **Call:** `prandtl_meyer_angle($gamma, $mach)`. Single precision: `prandtl_meyer_angle_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The Prandtl-Meyer angle (radian). It is 0 at Mach 1. `prandtl_meyer_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(prandtl_meyer_angle prandtl_meyer_angle_f32);

printf "f64: %.6f\n", prandtl_meyer_angle(1.4, 2);
printf "f32: %.6f\n", prandtl_meyer_angle_f32(1.4, 2);
```

```text
f64: 0.460414
f32: 0.460414
```

- **Method:** Closed formula of the Mach number and gamma.

### `prandtl_meyer_max_angle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

- **Call:** `prandtl_meyer_max_angle($gamma)`. Single precision: `prandtl_meyer_max_angle_f32($gamma)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |

- **Result:** one Perl number. The limit angle (radian). `prandtl_meyer_max_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is not finite (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(prandtl_meyer_max_angle prandtl_meyer_max_angle_f32);

printf "f64: %.6f\n", prandtl_meyer_max_angle(1.4);
printf "f32: %.6f\n", prandtl_meyer_max_angle_f32(1.4);
```

```text
f64: 2.276853
f32: 2.276853
```

- **Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtl_meyer_mach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

- **Call:** `prandtl_meyer_mach($gamma, $nu)`. Single precision: `prandtl_meyer_mach_f32($gamma, $nu)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `nu` | number | radian | the Prandtl-Meyer angle. | It is finite, at least 0 and below the limit angle. |

- **Result:** one Perl number. The Mach number (no unit), at least 1. `prandtl_meyer_mach_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `nu` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - `nu` is at or above the limit angle (`Error::NoValue`). Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(prandtl_meyer_mach prandtl_meyer_mach_f32);

printf "f64: %.6f\n", prandtl_meyer_mach(1.4, 0.4);
printf "f32: %.6f\n", prandtl_meyer_mach_f32(1.4, 0.4);
```

```text
f64: 1.876461
f32: 1.876461
```

- **Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansion_fan_mach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

- **Call:** `expansion_fan_mach($gamma, $mach, $turn)`. Single precision: `expansion_fan_mach_f32($gamma, $mach, $turn)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the Mach number before the corner. | It is finite and at least 1. |
  | `turn` | number | radian | the angle of the corner. | It is finite and at least 0. |

- **Result:** one Perl number. The Mach number after the corner (no unit). `expansion_fan_mach_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`Error::NoValue`). Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(expansion_fan_mach expansion_fan_mach_f32);

printf "f64: %.6f\n", expansion_fan_mach(1.4, 2, 0.1);
printf "f32: %.6f\n", expansion_fan_mach_f32(1.4, 2, 0.1);
```

```text
f64: 2.214567
f32: 2.214567
```

- **Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `mach_angle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

- **Call:** `mach_angle($mach)`. Single precision: `mach_angle_f32($mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** one Perl number. The Mach angle (radian). It is pi / 2 at Mach 1. `mach_angle_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is not finite (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(mach_angle mach_angle_f32);

printf "f64: %.6f\n", mach_angle(2);
printf "f32: %.6f\n", mach_angle_f32(2);
```

```text
f64: 0.523599
f32: 0.523599
```

- **Method:** The arcsine of one over the Mach number.

### `rayleigh_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `rayleigh_pressure_ratio($gamma, $mach)`. Single precision: `rayleigh_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). `rayleigh_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_pressure_ratio rayleigh_pressure_ratio_f32);

printf "f64: %.6f\n", rayleigh_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_pressure_ratio_f32(1.4, 2);
```

```text
f64: 0.363636
f32: 0.363636
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_temperature_ratio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

- **Call:** `rayleigh_temperature_ratio($gamma, $mach)`. Single precision: `rayleigh_temperature_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). `rayleigh_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_temperature_ratio rayleigh_temperature_ratio_f32);

printf "f64: %.6f\n", rayleigh_temperature_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_temperature_ratio_f32(1.4, 2);
```

```text
f64: 0.528926
f32: 0.528926
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

- **Call:** `rayleigh_density_ratio($gamma, $mach)`. Single precision: `rayleigh_density_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** one Perl number. The ratio rho/rho*, the density over the density at Mach 1 (no unit). `rayleigh_density_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_density_ratio rayleigh_density_ratio_f32);

printf "f64: %.6f\n", rayleigh_density_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_density_ratio_f32(1.4, 2);
```

```text
f64: 0.687500
f32: 0.687500
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

- **Call:** `rayleigh_velocity_ratio($gamma, $mach)`. Single precision: `rayleigh_velocity_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio u/u*, the speed over the speed at Mach 1 (no unit). `rayleigh_velocity_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_velocity_ratio rayleigh_velocity_ratio_f32);

printf "f64: %.6f\n", rayleigh_velocity_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_velocity_ratio_f32(1.4, 2);
```

```text
f64: 1.454545
f32: 1.454545
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_temperature_ratio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

- **Call:** `rayleigh_total_temperature_ratio($gamma, $mach)`. Single precision: `rayleigh_total_temperature_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit). `rayleigh_total_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_total_temperature_ratio rayleigh_total_temperature_ratio_f32);

printf "f64: %.6f\n", rayleigh_total_temperature_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_total_temperature_ratio_f32(1.4, 2);
```

```text
f64: 0.793388
f32: 0.793388
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `rayleigh_total_pressure_ratio($gamma, $mach)`. Single precision: `rayleigh_total_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | number | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** one Perl number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). `rayleigh_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - The result is too large for the number type (`Error::NoValue`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_total_pressure_ratio rayleigh_total_pressure_ratio_f32);

printf "f64: %.6f\n", rayleigh_total_pressure_ratio(1.4, 2);
printf "f32: %.6f\n", rayleigh_total_pressure_ratio_f32(1.4, 2);
```

```text
f64: 1.503096
f32: 1.503096
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_mach_from_total_temperature_ratio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `rayleigh_mach_from_total_temperature_ratio($gamma, $ratio, $regime)`. Single precision: `rayleigh_mach_from_total_temperature_ratio_f32($gamma, $ratio, $regime)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | T0/T0*, the stagnation temperature over that at Mach 1. | It is finite and at least 0. The branch gives the upper limit. |
  | `regime` | string or integer | none | Which of the two possible answers you want. | `'subsonic'` or 0; `'supersonic'` or 1. Case does not matter. |

- **Result:** one Perl number. The Mach number (no unit) on the branch that you chose. `rayleigh_mach_from_total_temperature_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_mach_from_total_temperature_ratio rayleigh_mach_from_total_temperature_ratio_f32);

printf "f64: %.6f\n", rayleigh_mach_from_total_temperature_ratio(1.4, 0.8, 'supersonic');
printf "f32: %.6f\n", rayleigh_mach_from_total_temperature_ratio_f32(1.4, 0.8, 'supersonic');
```

```text
f64: 1.967379
f32: 1.967379
```

- **Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleigh_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `rayleigh_mach_from_total_pressure_ratio($gamma, $ratio, $regime)`. Single precision: `rayleigh_mach_from_total_pressure_ratio_f32($gamma, $ratio, $regime)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 0. The branch gives the range. |
  | `regime` | string or integer | none | Which of the two possible answers you want. | `'subsonic'` or 0; `'supersonic'` or 1. Case does not matter. |

- **Result:** one Perl number. The Mach number (no unit) on the branch that you chose. `rayleigh_mach_from_total_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`. Correct the input and call again.
  - The solver does not finish (`Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_mach_from_total_pressure_ratio rayleigh_mach_from_total_pressure_ratio_f32);

printf "f64: %.6f\n", rayleigh_mach_from_total_pressure_ratio(1.4, 1.2, 'subsonic');
printf "f32: %.6f\n", rayleigh_mach_from_total_pressure_ratio_f32(1.4, 1.2, 'subsonic');
```

```text
f64: 0.296359
f32: 0.296359
```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `rayleigh_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `rayleigh_mach_from_pressure_ratio($gamma, $ratio)`. Single precision: `rayleigh_mach_from_pressure_ratio_f32($gamma, $ratio)`.
- **Inputs:** each number is a Perl number.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | number | none | p/p*, the pressure over that at Mach 1. | It is finite, above 0 and below gamma + 1. |

- **Result:** one Perl number. The Mach number (no unit). `rayleigh_mach_from_pressure_ratio_f32` rounds each input to f32, computes in f32 and widens the result exactly to a Perl number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  A wrong argument count dies first with a plain Carp message.
  - `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or at least gamma + 1 gives `Error::NoValue`. Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible qw(rayleigh_mach_from_pressure_ratio rayleigh_mach_from_pressure_ratio_f32);

printf "f64: %.6f\n", rayleigh_mach_from_pressure_ratio(1.4, 0.5);
printf "f32: %.6f\n", rayleigh_mach_from_pressure_ratio_f32(1.4, 0.5);
```

```text
f64: 1.647509
f32: 1.647509
```

- **Method:** Inverts the closed formula of the pressure ratio.

The functions from `conical_shock_flow_taylor_maccoll` to `vibrational_normal_shock` below are in the module `Math::RiceMath::FluidCompressible::X28`. Import them from that module. They use the `_f32` suffix in the same way.

### `conical_shock_flow_taylor_maccoll`

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

- **Call:** `conical_shock_flow_taylor_maccoll($gamma, $mach, $beta)`. Single precision: `conical_shock_flow_taylor_maccoll_f32($gamma, $mach, $beta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** A list of 3 numbers: cone_angle, surface_mach, surface_pressure_ratio.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(conical_shock_flow_taylor_maccoll conical_shock_flow_taylor_maccoll_f32);

printf "f64: %.6f\n", (conical_shock_flow_taylor_maccoll(1.3, 2.0, 0.7))[0];
printf "f32: %.6f\n", (conical_shock_flow_taylor_maccoll_f32(1.3, 2.0, 0.7))[0];
```

```text
f64: 0.401859
f32: 0.401860
```

- **Method:** Taylor-Maccoll equations integrated with fixed-step fourth-order Runge-Kutta.

### `conical_shock_max_cone_angle_taylor_maccoll`

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

- **Call:** `conical_shock_max_cone_angle_taylor_maccoll($gamma, $mach)`. Single precision: `conical_shock_max_cone_angle_taylor_maccoll_f32($gamma, $mach)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(conical_shock_max_cone_angle_taylor_maccoll conical_shock_max_cone_angle_taylor_maccoll_f32);

printf "f64: %.6f\n", conical_shock_max_cone_angle_taylor_maccoll(1.3, 2.0);
printf "f32: %.6f\n", conical_shock_max_cone_angle_taylor_maccoll_f32(1.3, 2.0);
```

```text
f64: 0.738838
f32: 0.738843
```

- **Method:** Golden-section search over Taylor-Maccoll cone solutions.

### `conical_shock_wave_angle_taylor_maccoll`

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

- **Call:** `conical_shock_wave_angle_taylor_maccoll($gamma, $mach, $theta, $branch)`. Single precision: `conical_shock_wave_angle_taylor_maccoll_f32($gamma, $mach, $theta, $branch)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `theta` | number | radian | The cone half angle. | It is finite and above 0. |
  | `branch` | string or integer | no unit | Which of the two possible shocks you want. | `'weak'` or 0; `'strong'` or 1. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(conical_shock_wave_angle_taylor_maccoll conical_shock_wave_angle_taylor_maccoll_f32);

printf "f64: %.6f\n", conical_shock_wave_angle_taylor_maccoll(1.3, 2.0, 0.15, 'weak');
printf "f32: %.6f\n", conical_shock_wave_angle_taylor_maccoll_f32(1.3, 2.0, 0.15, 'weak');
```

```text
f64: 0.535458
f32: 0.535458
```

- **Method:** Taylor-Maccoll cone solutions with branch selection and bisection.

### `shock_polar_velocity`

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

- **Call:** `shock_polar_velocity($gamma, $mach, $beta)`. Single precision: `shock_polar_velocity_f32($gamma, $mach, $beta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** A list of 2 numbers: u, v.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(shock_polar_velocity shock_polar_velocity_f32);

printf "f64: %.6f\n", (shock_polar_velocity(1.3, 2.0, 0.7))[0];
printf "f32: %.6f\n", (shock_polar_velocity_f32(1.3, 2.0, 0.7))[0];
```

```text
f64: 0.856507
f32: 0.856507
```

- **Method:** Oblique-shock relations and the density jump.

### `shock_polar_pressure`

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

- **Call:** `shock_polar_pressure($gamma, $mach, $beta)`. Single precision: `shock_polar_pressure_f32($gamma, $mach, $beta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** A list of 2 numbers: deflection, pressure_ratio.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(shock_polar_pressure shock_polar_pressure_f32);

printf "f64: %.6f\n", (shock_polar_pressure(1.3, 2.0, 0.7))[0];
printf "f32: %.6f\n", (shock_polar_pressure_f32(1.3, 2.0, 0.7))[0];
```

```text
f64: 0.196339
f32: 0.196339
```

- **Method:** Oblique-shock deflection and normal-shock pressure from the normal Mach component.

### `oblique_shock_regular_reflection`

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

- **Call:** `oblique_shock_regular_reflection($gamma, $mach, $beta, $branch)`. Single precision: `oblique_shock_regular_reflection_f32($gamma, $mach, $beta, $branch)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |
  | `branch` | string or integer | no unit | Which of the two possible shocks you want. | `'weak'` or 0; `'strong'` or 1. |

- **Result:** A list of 6 numbers: deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(oblique_shock_regular_reflection oblique_shock_regular_reflection_f32);

printf "f64: %.6f\n", (oblique_shock_regular_reflection(1.3, 2.0, 0.6, 'weak'))[0];
printf "f32: %.6f\n", (oblique_shock_regular_reflection_f32(1.3, 2.0, 0.6, 'weak'))[0];
```

```text
f64: 0.092775
f32: 0.092775
```

- **Method:** Two consecutive oblique shocks with equal and opposite flow turns.

### `end_wall_reflected_shock_pressure_ratio`

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

- **Call:** `end_wall_reflected_shock_pressure_ratio($gamma, $mach)`. Single precision: `end_wall_reflected_shock_pressure_ratio_f32($gamma, $mach)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(end_wall_reflected_shock_pressure_ratio end_wall_reflected_shock_pressure_ratio_f32);

printf "f64: %.6f\n", end_wall_reflected_shock_pressure_ratio(1.3, 2.0);
printf "f32: %.6f\n", end_wall_reflected_shock_pressure_ratio_f32(1.3, 2.0);
```

```text
f64: 3.437500
f32: 3.437500
```

- **Method:** Closed reflected-shock pressure relation from the incident pressure ratio.

### `vibrational_gamma`

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

- **Call:** `vibrational_gamma($gamma, $theta_v, $temperature)`. Single precision: `vibrational_gamma_f32($gamma, $theta_v, $temperature)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(vibrational_gamma vibrational_gamma_f32);

printf "f64: %.6f\n", vibrational_gamma(1.3, 3055, 500);
printf "f32: %.6f\n", vibrational_gamma_f32(1.3, 3055, 500);
```

```text
f64: 1.292689
f32: 1.292688
```

- **Method:** Specific heat of one equilibrium harmonic-oscillator vibration mode.

### `vibrational_isentropic_mach`

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

- **Call:** `vibrational_isentropic_mach($gamma, $theta_v, $total_temperature, $temperature)`. Single precision: `vibrational_isentropic_mach_f32($gamma, $theta_v, $total_temperature, $temperature)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `total_temperature` | number | kelvin | The total temperature. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(vibrational_isentropic_mach vibrational_isentropic_mach_f32);

printf "f64: %.6f\n", vibrational_isentropic_mach(1.3, 3055, 2000, 500);
printf "f32: %.6f\n", vibrational_isentropic_mach_f32(1.3, 3055, 2000, 500);
```

```text
f64: 4.765829
f32: 4.765829
```

- **Method:** Energy balance with temperature-dependent enthalpy and sound speed.

### `vibrational_isentropic_pressure_ratio`

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

- **Call:** `vibrational_isentropic_pressure_ratio($gamma, $theta_v, $total_temperature, $temperature)`. Single precision: `vibrational_isentropic_pressure_ratio_f32($gamma, $theta_v, $total_temperature, $temperature)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `total_temperature` | number | kelvin | The total temperature. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(vibrational_isentropic_pressure_ratio vibrational_isentropic_pressure_ratio_f32);

printf "f64: %.6f\n", vibrational_isentropic_pressure_ratio(1.3, 3055, 2000, 500);
printf "f32: %.6f\n", vibrational_isentropic_pressure_ratio_f32(1.3, 3055, 2000, 500);
```

```text
f64: 780.317036
f32: 780.314148
```

- **Method:** Exponential of the temperature-dependent entropy difference.

### `vibrational_normal_shock`

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

- **Call:** `vibrational_normal_shock($gamma, $theta_v, $mach, $temperature)`. Single precision: `vibrational_normal_shock_f32($gamma, $theta_v, $mach, $temperature)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A list of 3 numbers: pressure_ratio, density_ratio, temperature_ratio.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
  - No value exists, or the solver does not finish (`Error::NoValue`, `Error::NoConvergence`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::X28 qw(vibrational_normal_shock vibrational_normal_shock_f32);

printf "f64: %.6f\n", (vibrational_normal_shock(1.3, 3055, 2.0, 500))[0];
printf "f32: %.6f\n", (vibrational_normal_shock_f32(1.3, 3055, 2.0, 500))[0];
```

```text
f64: 4.403031
f32: 4.403030
```

- **Method:** Bisection of the energy balance with mass and momentum conservation.

The functions from `isothermal_choke_pressure_ratio` to `volumetric_flow_at_reference` below are in the module `Math::RiceMath::FluidCompressible::PipeFlow`. Import them from that module. They use the `_f32` suffix in the same way. The C library has only the plain form of these functions.

### `isothermal_choke_pressure_ratio`

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

- **Call:** `isothermal_choke_pressure_ratio($loss)`. Single precision: `isothermal_choke_pressure_ratio_f32($loss)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loss` | number | no unit | The friction loss f L / D. | It is finite and at least 0. |

- **Result:** A number: the ratio p1 / p2* (no unit).
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(isothermal_choke_pressure_ratio isothermal_choke_pressure_ratio_f32);

printf "f64: %.6f\n", isothermal_choke_pressure_ratio(40);
printf "f32: %.6f\n", isothermal_choke_pressure_ratio_f32(40);
```

```text
f64: 6.693449
f32: 6.693449
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isothermal_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

- **Call:** `isothermal_mass_flux($p1, $p2, $temperature, $gas_constant, $friction_factor, $length, $diameter)`. Single precision: `isothermal_mass_flux_f32($p1, $p2, $temperature, $gas_constant, $friction_factor, $length, $diameter)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The inlet pressure. | It is finite and greater than 0. |
  | `p2` | number | pascal | The outlet pressure. | It is finite and greater than 0, and not above the inlet pressure. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and greater than 0. |
  | `gas_constant` | number | J/(kg K) | The gas constant of the gas. | It is finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and greater than 0. |
  | `length` | number | metre | The pipe length. | It is finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | It is finite and greater than 0. |

- **Result:** A list of 3 numbers: mass_flux, outlet_pressure, choked (1 when the flow is at its maximum, else 0).
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(isothermal_mass_flux isothermal_mass_flux_f32);

printf "f64: %.6f\n", (isothermal_mass_flux(5e5, 4.5e5, 300, 287.05, 0.02, 100, 0.05))[0];
printf "f32: %.6f\n", (isothermal_mass_flux_f32(5e5, 4.5e5, 300, 287.05, 0.02, 100, 0.05))[0];
```

```text
f64: 117.121458
f32: 117.121460
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isothermal_outlet_pressure`

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

- **Call:** `isothermal_outlet_pressure($p1, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)`. Single precision: `isothermal_outlet_pressure_f32($p1, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The inlet pressure. | It is finite and greater than 0. |
  | `mass_flux` | number | kg/(m^2 s) | The mass flow for each unit of pipe area. | It is finite and greater than 0. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and greater than 0. |
  | `gas_constant` | number | J/(kg K) | The gas constant of the gas. | It is finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and greater than 0. |
  | `length` | number | metre | The pipe length. | It is finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | It is finite and greater than 0. |

- **Result:** A number: the outlet pressure in pascal.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(isothermal_outlet_pressure isothermal_outlet_pressure_f32);

printf "f64: %.6f\n", isothermal_outlet_pressure(5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);
printf "f32: %.6f\n", isothermal_outlet_pressure_f32(5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);
```

```text
f64: 450920.904675
f32: 450920.937500
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isothermal_inlet_pressure`

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

- **Call:** `isothermal_inlet_pressure($p2, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)`. Single precision: `isothermal_inlet_pressure_f32($p2, $mass_flux, $temperature, $gas_constant, $friction_factor, $length, $diameter)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p2` | number | pascal | The outlet pressure. | It is finite and greater than 0, and not above the inlet pressure. |
  | `mass_flux` | number | kg/(m^2 s) | The mass flow for each unit of pipe area. | It is finite and greater than 0. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and greater than 0. |
  | `gas_constant` | number | J/(kg K) | The gas constant of the gas. | It is finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and greater than 0. |
  | `length` | number | metre | The pipe length. | It is finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | It is finite and greater than 0. |

- **Result:** A number: the inlet pressure in pascal.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(isothermal_inlet_pressure isothermal_inlet_pressure_f32);

printf "f64: %.6f\n", isothermal_inlet_pressure(4.5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);
printf "f32: %.6f\n", isothermal_inlet_pressure_f32(4.5e5, 116.1, 300, 287.05, 0.02, 100, 0.05);
```

```text
f64: 499170.541351
f32: 499170.531250
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `adiabatic_mass_flux`

**In plain words:** Tells you how much gas per area flows through a pipe with friction and no heat exchange when you know the pressure at both ends.

- **Call:** `adiabatic_mass_flux($gamma, $p1, $t1, $p2, $gas_constant, $loss)`. Single precision: `adiabatic_mass_flux_f32($gamma, $p1, $t1, $p2, $gas_constant, $loss)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `p1` | number | pascal | The inlet pressure. | It is finite and greater than 0. |
  | `t1` | number | kelvin | The inlet temperature. | It is finite and greater than 0. |
  | `p2` | number | pascal | The outlet pressure. | It is finite and greater than 0, and not above the inlet pressure. |
  | `gas_constant` | number | J/(kg K) | The gas constant of the gas. | It is finite and greater than 0. |
  | `loss` | number | no unit | The friction loss f L / D. | It is finite and at least 0. |

- **Result:** A list of 6 numbers: mass_flux, mach_1, mach_2, temperature_2, outlet_pressure, choked (1 when the flow is at its maximum, else 0).
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:** The call is in list context, so the example prints the first number of the list.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(adiabatic_mass_flux adiabatic_mass_flux_f32);

printf "f64: %.6f\n", (adiabatic_mass_flux(1.4, 3e5, 300, 2.5e5, 287.05, 5))[0];
printf "f32: %.6f\n", (adiabatic_mass_flux_f32(1.4, 3e5, 300, 2.5e5, 287.05, 5))[0];
```

```text
f64: 244.330321
f32: 244.330322
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `volumetric_flow_at_reference`

**In plain words:** Tells you the volume of a gas flow at a chosen reference pressure and temperature when you know its mass flow.

- **Call:** `volumetric_flow_at_reference($mass_flow, $gas_constant, $reference_pressure, $reference_temperature)`. Single precision: `volumetric_flow_at_reference_f32($mass_flow, $gas_constant, $reference_pressure, $reference_temperature)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `mass_flow` | number | kg/s | The mass flow. | It is finite and at least 0. |
  | `gas_constant` | number | J/(kg K) | The gas constant of the gas. | It is finite and greater than 0. |
  | `reference_pressure` | number | pascal | The pressure of the reference state. | It is finite and greater than 0. |
  | `reference_temperature` | number | kelvin | The temperature of the reference state. | It is finite and greater than 0. |

- **Result:** A number: the volume flow in m^3/s at the reference state.
- **Errors:** the function throws an error object (see [Errors](#errors)).
  - An input is outside its allowed range (`Error::InvalidInput`). Correct the input and call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::PipeFlow qw(volumetric_flow_at_reference volumetric_flow_at_reference_f32);

printf "f64: %.6f\n", volumetric_flow_at_reference(2, 287.05, 101325, 273.15);
printf "f32: %.6f\n", volumetric_flow_at_reference_f32(2, 287.05, 101325, 273.15);
```

```text
f64: 1.547648
f32: 1.547648
```

- **Method:** The call goes to the C library, which runs the Rust function.

## Nozzle, compressor and pipeline functions

These functions are in the module `Math::RiceMath::FluidCompressible::NozzlePipeline`. Nothing is exported by default. Each function has an `_f32` form. A pipeline function takes a formula code and a hash reference with the 11 fields of the C struct `rm_comp_pipeline_input` (sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std). An invalid input throws `Error::InvalidInput`. The C library has no form with a margin of error for these functions.

### `nozzle_mass_flow_parameter`

**In plain words:** Gives the flow per unit area, scaled by the stagnation state, at one Mach number in a nozzle.

- **Call:** `nozzle_mass_flow_parameter($mach, $k)`. Single precision: `nozzle_mass_flow_parameter_f32($mach, $k)`.
- **Inputs:**
  - `mach` (number, no unit): The Mach number. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** One number: the mass flow parameter (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_mass_flow_parameter nozzle_mass_flow_parameter_f32);

printf "f64: %.6f\n", nozzle_mass_flow_parameter(0.3, 1.1);
printf "f32: %.6f\n", nozzle_mass_flow_parameter_f32(0.3, 1.1);
```

```text
f64: 0.300153
f32: 0.300153
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_choked_flow_parameter`

**In plain words:** Gives the largest value of the mass flow parameter, which is the value at Mach 1.

- **Call:** `nozzle_choked_flow_parameter($k)`. Single precision: `nozzle_choked_flow_parameter_f32($k)`.
- **Inputs:**
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** One number: the choked flow parameter (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_choked_flow_parameter nozzle_choked_flow_parameter_f32);

printf "f64: %.6f\n", nozzle_choked_flow_parameter(1.1);
printf "f32: %.6f\n", nozzle_choked_flow_parameter_f32(1.1);
```

```text
f64: 0.628360
f32: 0.628360
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_mass_flow`

**In plain words:** Tells you the mass flow of gas through a nozzle section of known area and Mach number.

- **Call:** `nozzle_mass_flow($area, $mach, $p0, $t0, $k, $r)`. Single precision: `nozzle_mass_flow_f32($area, $mach, $p0, $t0, $k, $r)`.
- **Inputs:**
  - `area` (number, square metre): The flow area. It is finite and valid.
  - `mach` (number, no unit): The Mach number at that area. It is finite and valid.
  - `p0` (number, pascal): The stagnation pressure. It is finite and valid.
  - `t0` (number, kelvin): The stagnation temperature. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `r` (number, J/(kg K)): The gas constant of the gas. It is finite and valid.
- **Result:** One number: the mass flow in kg/s.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_mass_flow nozzle_mass_flow_f32);

printf "f64: %.6f\n", nozzle_mass_flow(0.001, 1.0, 1000000.0, 300, 1.4, 287.05);
printf "f32: %.6f\n", nozzle_mass_flow_f32(0.001, 1.0, 1000000.0, 300, 1.4, 287.05);
```

```text
f64: 2.333355
f32: 2.333355
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_choked_mass_flow`

**In plain words:** Tells you the largest mass flow that a nozzle throat can pass, when the flow is choked.

- **Call:** `nozzle_choked_mass_flow($throat_area, $p0, $t0, $k, $r)`. Single precision: `nozzle_choked_mass_flow_f32($throat_area, $p0, $t0, $k, $r)`.
- **Inputs:**
  - `throat_area` (number, square metre): The throat area. It is finite and valid.
  - `p0` (number, pascal): The stagnation pressure. It is finite and valid.
  - `t0` (number, kelvin): The stagnation temperature. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `r` (number, J/(kg K)): The gas constant of the gas. It is finite and valid.
- **Result:** One number: the choked mass flow in kg/s.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_choked_mass_flow nozzle_choked_mass_flow_f32);

printf "f64: %.6f\n", nozzle_choked_mass_flow(0.001, 1000000.0, 300, 1.4, 287.05);
printf "f32: %.6f\n", nozzle_choked_mass_flow_f32(0.001, 1000000.0, 300, 1.4, 287.05);
```

```text
f64: 2.333355
f32: 2.333355
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_throat_area_for_mass_flow`

**In plain words:** Tells you the throat area that passes a given mass flow when the flow is choked.

- **Call:** `nozzle_throat_area_for_mass_flow($mdot, $p0, $t0, $k, $r)`. Single precision: `nozzle_throat_area_for_mass_flow_f32($mdot, $p0, $t0, $k, $r)`.
- **Inputs:**
  - `mdot` (number, kg/s): The mass flow. It is finite and valid.
  - `p0` (number, pascal): The stagnation pressure. It is finite and valid.
  - `t0` (number, kelvin): The stagnation temperature. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `r` (number, J/(kg K)): The gas constant of the gas. It is finite and valid.
- **Result:** One number: the throat area in square metres.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_throat_area_for_mass_flow nozzle_throat_area_for_mass_flow_f32);

printf "f64: %.6f\n", nozzle_throat_area_for_mass_flow(2.333355315510635, 1000000.0, 300, 1.4, 287.05);
printf "f32: %.6f\n", nozzle_throat_area_for_mass_flow_f32(2.333355315510635, 1000000.0, 300, 1.4, 287.05);
```

```text
f64: 0.001000
f32: 0.001000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_critical_pressure_ratio`

**In plain words:** Gives the pressure ratio p / p0 at which the flow in a nozzle reaches Mach 1.

- **Call:** `nozzle_critical_pressure_ratio($k)`. Single precision: `nozzle_critical_pressure_ratio_f32($k)`.
- **Inputs:**
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** One number: the critical pressure ratio (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_critical_pressure_ratio nozzle_critical_pressure_ratio_f32);

printf "f64: %.6f\n", nozzle_critical_pressure_ratio(1.1);
printf "f32: %.6f\n", nozzle_critical_pressure_ratio_f32(1.1);
```

```text
f64: 0.584679
f32: 0.584680
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_thrust_coefficient`

**In plain words:** Gives the thrust coefficient of a nozzle from its area ratio and the ambient pressure ratio.

- **Call:** `nozzle_thrust_coefficient($area_ratio, $ambient_pressure_ratio, $k)`. Single precision: `nozzle_thrust_coefficient_f32($area_ratio, $ambient_pressure_ratio, $k)`.
- **Inputs:**
  - `area_ratio` (number, no unit): The exit area over the throat area. It is finite and valid.
  - `ambient_pressure_ratio` (number, no unit): The ambient pressure over the chamber pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** One number: the thrust coefficient (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_thrust_coefficient nozzle_thrust_coefficient_f32);

printf "f64: %.6f\n", nozzle_thrust_coefficient(2.0, 0.01, 1.4);
printf "f32: %.6f\n", nozzle_thrust_coefficient_f32(2.0, 0.01, 1.4);
```

```text
f64: 1.437600
f32: 1.437600
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_thrust`

**In plain words:** Gives the thrust from the throat area, the chamber pressure and the thrust coefficient.

- **Call:** `nozzle_thrust($throat_area, $p0, $coefficient)`. Single precision: `nozzle_thrust_f32($throat_area, $p0, $coefficient)`.
- **Inputs:**
  - `throat_area` (number, square metre): The throat area. It is finite and valid.
  - `p0` (number, pascal): The chamber pressure. It is finite and valid.
  - `coefficient` (number, no unit): The thrust coefficient. It is finite and valid.
- **Result:** One number: the thrust in newtons.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_thrust nozzle_thrust_f32);

printf "f64: %.6f\n", nozzle_thrust(0.001, 1000000.0, 1.5);
printf "f32: %.6f\n", nozzle_thrust_f32(0.001, 1000000.0, 1.5);
```

```text
f64: 1500.000000
f32: 1500.000122
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_characteristic_velocity`

**In plain words:** Gives the characteristic velocity c* of a chamber from its temperature and gas.

- **Call:** `nozzle_characteristic_velocity($t0, $k, $r)`. Single precision: `nozzle_characteristic_velocity_f32($t0, $k, $r)`.
- **Inputs:**
  - `t0` (number, kelvin): The chamber temperature. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `r` (number, J/(kg K)): The gas constant of the gas. It is finite and valid.
- **Result:** One number: c* in m/s.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_characteristic_velocity nozzle_characteristic_velocity_f32);

printf "f64: %.6f\n", nozzle_characteristic_velocity(3000, 1.2, 400);
printf "f32: %.6f\n", nozzle_characteristic_velocity_f32(3000, 1.2, 400);
```

```text
f64: 1689.117138
f32: 1689.117188
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_specific_impulse`

**In plain words:** Gives the specific impulse from the thrust coefficient and the characteristic velocity.

- **Call:** `nozzle_specific_impulse($thrust_coefficient, $characteristic_velocity)`. Single precision: `nozzle_specific_impulse_f32($thrust_coefficient, $characteristic_velocity)`.
- **Inputs:**
  - `thrust_coefficient` (number, no unit): The thrust coefficient. It is finite and valid.
  - `characteristic_velocity` (number, m/s): The characteristic velocity c*. It is finite and valid.
- **Result:** One number: the specific impulse in seconds.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_specific_impulse nozzle_specific_impulse_f32);

printf "f64: %.6f\n", nozzle_specific_impulse(1.5, 1689.117138066511);
printf "f32: %.6f\n", nozzle_specific_impulse_f32(1.5, 1689.117138066511);
```

```text
f64: 258.363020
f32: 258.363037
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_discharge_mass_flow`

**In plain words:** Tells you the mass flow of a nozzle for a given back pressure, with a discharge coefficient, and says if it is choked.

- **Call:** `nozzle_discharge_mass_flow($area, $p0, $t0, $back_pressure, $k, $r, $discharge_coefficient)`. Single precision: `nozzle_discharge_mass_flow_f32($area, $p0, $t0, $back_pressure, $k, $r, $discharge_coefficient)`.
- **Inputs:**
  - `area` (number, square metre): The throat area. It is finite and valid.
  - `p0` (number, pascal): The stagnation pressure. It is finite and valid.
  - `t0` (number, kelvin): The stagnation temperature. It is finite and valid.
  - `back_pressure` (number, pascal): The pressure after the nozzle. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `r` (number, J/(kg K)): The gas constant of the gas. It is finite and valid.
  - `discharge_coefficient` (number, no unit): The discharge coefficient. It is finite and valid.
- **Result:** A list of 2 numbers: the mass flow in kg/s and the choked flag (1 or 0).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:** The first number of the result is printed.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_discharge_mass_flow nozzle_discharge_mass_flow_f32);

printf "f64: %.6f\n", (nozzle_discharge_mass_flow(0.001, 1000000.0, 300, 800000.0, 1.4, 287.05, 0.9))[0];
printf "f32: %.6f\n", (nozzle_discharge_mass_flow_f32(0.001, 1000000.0, 300, 800000.0, 1.4, 287.05, 0.9))[0];
```

```text
f64: 1.719505
f32: 1.719505
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_pressure_ratios`

**In plain words:** Gives three characteristic pressure ratios of a converging-diverging nozzle of a given area ratio.

- **Call:** `nozzle_pressure_ratios($area_ratio, $k)`. Single precision: `nozzle_pressure_ratios_f32($area_ratio, $k)`.
- **Inputs:**
  - `area_ratio` (number, no unit): The exit area over the throat area. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** A list of 3 numbers: the pressure ratios r1, r2 and r3 (no unit), as the C header defines them.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:** The first number of the result is printed.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_pressure_ratios nozzle_pressure_ratios_f32);

printf "f64: %.6f\n", (nozzle_pressure_ratios(2.0, 1.4))[0];
printf "f32: %.6f\n", (nozzle_pressure_ratios_f32(2.0, 1.4))[0];
```

```text
f64: 0.937163
f32: 0.937163
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_shock_location`

**In plain words:** Finds the normal shock inside the diverging part of a nozzle for a given back pressure.

- **Call:** `nozzle_shock_location($area_ratio, $back_pressure_ratio, $k)`. Single precision: `nozzle_shock_location_f32($area_ratio, $back_pressure_ratio, $k)`.
- **Inputs:**
  - `area_ratio` (number, no unit): The exit area over the throat area. It is finite and valid.
  - `back_pressure_ratio` (number, no unit): The back pressure over the stagnation pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** A list of 4 numbers: the Mach number before the shock, the area ratio at the shock, the exit Mach number and the total pressure ratio across the shock. It is an error when the back pressure puts no shock in the nozzle.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:** The first number of the result is printed.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_shock_location nozzle_shock_location_f32);

printf "f64: %.6f\n", (nozzle_shock_location(2.0, 0.6, 1.4))[0];
printf "f32: %.6f\n", (nozzle_shock_location_f32(2.0, 0.6, 1.4))[0];
```

```text
f64: 2.047157
f32: 2.047158
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isothermal_work_compression`

**In plain words:** Gives the work to compress a gas at constant temperature, for one mole.

- **Call:** `isothermal_work_compression($p1, $p2, $t, $z)`. Single precision: `isothermal_work_compression_f32($p1, $p2, $t, $z)`.
- **Inputs:**
  - `p1` (number, pascal): The inlet pressure. It is finite and valid.
  - `p2` (number, pascal): The outlet pressure. It is finite and valid.
  - `t` (number, kelvin): The gas temperature. It is finite and valid.
  - `z` (number, no unit): The compressibility factor. It is finite and valid.
- **Result:** One number: the work in J/mol.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(isothermal_work_compression isothermal_work_compression_f32);

printf "f64: %.6f\n", isothermal_work_compression(100000.0, 1000000.0, 300, 1);
printf "f32: %.6f\n", isothermal_work_compression_f32(100000.0, 1000000.0, 300, 1);
```

```text
f64: 5743.427304
f32: 5743.427734
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isentropic_work_compression`

**In plain words:** Gives the work to compress a gas with an isentropic efficiency, for one mole.

- **Call:** `isentropic_work_compression($t1, $k, $p1, $p2, $z, $eta)`. Single precision: `isentropic_work_compression_f32($t1, $k, $p1, $p2, $z, $eta)`.
- **Inputs:**
  - `t1` (number, kelvin): The inlet temperature. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `p1` (number, pascal): The inlet pressure. It is finite and valid.
  - `p2` (number, pascal): The outlet pressure. It is finite and valid.
  - `z` (number, no unit): The compressibility factor. It is finite and valid.
  - `eta` (number, no unit): The isentropic efficiency, above 0 and not above 1. It is finite and valid.
- **Result:** One number: the work in J/mol.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(isentropic_work_compression isentropic_work_compression_f32);

printf "f64: %.6f\n", isentropic_work_compression(300, 1.4, 100000.0, 1000000.0, 1, 0.78);
printf "f32: %.6f\n", isentropic_work_compression_f32(300, 1.4, 100000.0, 1000000.0, 1, 0.78);
```

```text
f64: 10416.876986
f32: 10416.877930
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isentropic_t_rise_compression`

**In plain words:** Gives the rise of the gas temperature in a compressor with an isentropic efficiency.

- **Call:** `isentropic_t_rise_compression($t1, $p1, $p2, $k, $eta)`. Single precision: `isentropic_t_rise_compression_f32($t1, $p1, $p2, $k, $eta)`.
- **Inputs:**
  - `t1` (number, kelvin): The inlet temperature. It is finite and valid.
  - `p1` (number, pascal): The inlet pressure. It is finite and valid.
  - `p2` (number, pascal): The outlet pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `eta` (number, no unit): The isentropic efficiency, above 0 and not above 1. It is finite and valid.
- **Result:** One number: the temperature rise in kelvin.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(isentropic_t_rise_compression isentropic_t_rise_compression_f32);

printf "f64: %.6f\n", isentropic_t_rise_compression(286.8, 54050, 432400, 1.4, 0.78);
printf "f32: %.6f\n", isentropic_t_rise_compression_f32(286.8, 54050, 432400, 1.4, 0.78);
```

```text
f64: 585.162941
f32: 585.162903
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `polytropic_exponent`

**In plain words:** Gives the polytropic exponent n of a compression from the polytropic efficiency.

- **Call:** `polytropic_exponent($k, $eta_p)`. Single precision: `polytropic_exponent_f32($k, $eta_p)`.
- **Inputs:**
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `eta_p` (number, no unit): The polytropic efficiency. It is finite and valid.
- **Result:** One number: the exponent n (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(polytropic_exponent polytropic_exponent_f32);

printf "f64: %.6f\n", polytropic_exponent(1.4, 0.78);
printf "f32: %.6f\n", polytropic_exponent_f32(1.4, 0.78);
```

```text
f64: 1.578035
f32: 1.578035
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `polytropic_efficiency_from_exponent`

**In plain words:** Gives the polytropic efficiency from the polytropic exponent.

- **Call:** `polytropic_efficiency_from_exponent($k, $n)`. Single precision: `polytropic_efficiency_from_exponent_f32($k, $n)`.
- **Inputs:**
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `n` (number, no unit): The polytropic exponent. It is finite and valid.
- **Result:** One number: the polytropic efficiency (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(polytropic_efficiency_from_exponent polytropic_efficiency_from_exponent_f32);

printf "f64: %.6f\n", polytropic_efficiency_from_exponent(1.4, 1.578034682080925);
printf "f32: %.6f\n", polytropic_efficiency_from_exponent_f32(1.4, 1.578034682080925);
```

```text
f64: 0.780000
f32: 0.780000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `isentropic_efficiency_from_polytropic`

**In plain words:** Converts a polytropic efficiency to an isentropic efficiency for a given pressure ratio.

- **Call:** `isentropic_efficiency_from_polytropic($pressure_ratio, $k, $eta_p)`. Single precision: `isentropic_efficiency_from_polytropic_f32($pressure_ratio, $k, $eta_p)`.
- **Inputs:**
  - `pressure_ratio` (number, no unit): The outlet pressure over the inlet pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `eta_p` (number, no unit): The polytropic efficiency. It is finite and valid.
- **Result:** One number: the isentropic efficiency (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(isentropic_efficiency_from_polytropic isentropic_efficiency_from_polytropic_f32);

printf "f64: %.6f\n", isentropic_efficiency_from_polytropic(10, 1.4, 0.78);
printf "f32: %.6f\n", isentropic_efficiency_from_polytropic_f32(10, 1.4, 0.78);
```

```text
f64: 0.702761
f32: 0.702761
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `polytropic_efficiency_from_isentropic`

**In plain words:** Converts an isentropic efficiency to a polytropic efficiency for a given pressure ratio.

- **Call:** `polytropic_efficiency_from_isentropic($pressure_ratio, $k, $eta_s)`. Single precision: `polytropic_efficiency_from_isentropic_f32($pressure_ratio, $k, $eta_s)`.
- **Inputs:**
  - `pressure_ratio` (number, no unit): The outlet pressure over the inlet pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
  - `eta_s` (number, no unit): The isentropic efficiency. It is finite and valid.
- **Result:** One number: the polytropic efficiency (no unit).
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(polytropic_efficiency_from_isentropic polytropic_efficiency_from_isentropic_f32);

printf "f64: %.6f\n", polytropic_efficiency_from_isentropic(10, 1.4, 0.702761419126386);
printf "f32: %.6f\n", polytropic_efficiency_from_isentropic_f32(10, 1.4, 0.702761419126386);
```

```text
f64: 0.780000
f32: 0.780000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `compression_power`

**In plain words:** Gives the power of a compressor from the work for one mole and the molar flow.

- **Call:** `compression_power($work_per_mol, $molar_flow)`. Single precision: `compression_power_f32($work_per_mol, $molar_flow)`.
- **Inputs:**
  - `work_per_mol` (number, J/mol): The work for one mole. It is finite and valid.
  - `molar_flow` (number, mol/s): The molar flow. It is finite and valid.
- **Result:** One number: the power in watts.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(compression_power compression_power_f32);

printf "f64: %.6f\n", compression_power(5000, 3);
printf "f32: %.6f\n", compression_power_f32(5000, 3);
```

```text
f64: 15000.000000
f32: 15000.000000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `compression_power_mass`

**In plain words:** Gives the power of a compressor from the work for one mole, the molar mass and the mass flow.

- **Call:** `compression_power_mass($work_per_mol, $molar_mass, $mass_flow)`. Single precision: `compression_power_mass_f32($work_per_mol, $molar_mass, $mass_flow)`.
- **Inputs:**
  - `work_per_mol` (number, J/mol): The work for one mole. It is finite and valid.
  - `molar_mass` (number, kg/mol): The molar mass of the gas. It is finite and valid.
  - `mass_flow` (number, kg/s): The mass flow. It is finite and valid.
- **Result:** One number: the power in watts.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(compression_power_mass compression_power_mass_f32);

printf "f64: %.6f\n", compression_power_mass(5000, 0.016, 2);
printf "f32: %.6f\n", compression_power_mass_f32(5000, 0.016, 2);
```

```text
f64: 625000.000000
f32: 625000.000000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `nozzle_regime`

**In plain words:** Tells in which flow state a converging-diverging nozzle works.

- **Call:** `nozzle_regime($area_ratio, $back_pressure_ratio, $k)`. Single precision: `nozzle_regime_f32($area_ratio, $back_pressure_ratio, $k)`.
- **Inputs:**
  - `area_ratio` (number, no unit): The exit area over the throat area. It is finite and valid.
  - `back_pressure_ratio` (number, no unit): The back pressure over the stagnation pressure. It is finite and valid.
  - `k` (number, no unit): The ratio of specific heats. It is finite and valid.
- **Result:** One integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(nozzle_regime nozzle_regime_f32);

printf "f64: %.6f\n", nozzle_regime(2.0, 0.6, 1.4);
printf "f32: %.6f\n", nozzle_regime_f32(2.0, 0.6, 1.4);
```

```text
f64: 1.000000
f32: 1.000000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_flow`

**In plain words:** Gives the gas flow of a pipeline from the pressures at its two ends, for one pipeline formula.

- **Call:** `pipeline_flow($formula, $input)`. Single precision: `pipeline_flow_f32($formula, $input)`.
- **Inputs:**
  - `formula` (number, no unit): The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. It is finite and valid.
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
- **Result:** One number: the volume flow at the standard state in m^3/s.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_flow pipeline_flow_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", pipeline_flow(0, $in);
printf "f32: %.6f\n", pipeline_flow_f32(0, $in);
```

```text
f64: 34.866620
f32: 34.866619
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_flow_all`

**In plain words:** Gives the gas flow of a pipeline for all eight pipeline formulas.

- **Call:** `pipeline_flow_all($input)`. Single precision: `pipeline_flow_all_f32($input)`.
- **Inputs:**
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
- **Result:** A list of 8 numbers: the flows in the order of the formula codes.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:** The first number of the result is printed.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_flow_all pipeline_flow_all_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", (pipeline_flow_all($in))[0];
printf "f32: %.6f\n", (pipeline_flow_all_f32($in))[0];
```

```text
f64: 34.866620
f32: 34.866619
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_inlet_pressure`

**In plain words:** Gives the inlet pressure that a pipeline needs for a given flow, for one pipeline formula.

- **Call:** `pipeline_inlet_pressure($formula, $input, $q)`. Single precision: `pipeline_inlet_pressure_f32($formula, $input, $q)`.
- **Inputs:**
  - `formula` (number, no unit): The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. It is finite and valid.
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
  - `q` (number, m^3/s): The volume flow at the standard state. It is finite and valid.
- **Result:** One number: the inlet pressure in pascals.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_inlet_pressure pipeline_inlet_pressure_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", pipeline_inlet_pressure(0, $in, 30.0);
printf "f32: %.6f\n", pipeline_inlet_pressure_f32(0, $in, 30.0);
```

```text
f64: 7810574.714970
f32: 7810576.500000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_outlet_pressure`

**In plain words:** Gives the outlet pressure of a pipeline for a given flow, for one pipeline formula.

- **Call:** `pipeline_outlet_pressure($formula, $input, $q)`. Single precision: `pipeline_outlet_pressure_f32($formula, $input, $q)`.
- **Inputs:**
  - `formula` (number, no unit): The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. It is finite and valid.
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
  - `q` (number, m^3/s): The volume flow at the standard state. It is finite and valid.
- **Result:** One number: the outlet pressure in pascals.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_outlet_pressure pipeline_outlet_pressure_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", pipeline_outlet_pressure(0, $in, 30.0);
printf "f32: %.6f\n", pipeline_outlet_pressure_f32(0, $in, 30.0);
```

```text
f64: 4898461.250421
f32: 4898458.000000
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_length`

**In plain words:** Gives the pipeline length that passes a given flow, for one pipeline formula.

- **Call:** `pipeline_length($formula, $input, $q)`. Single precision: `pipeline_length_f32($formula, $input, $q)`.
- **Inputs:**
  - `formula` (number, no unit): The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. It is finite and valid.
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
  - `q` (number, m^3/s): The volume flow at the standard state. It is finite and valid.
- **Result:** One number: the length in metres.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_length pipeline_length_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", pipeline_length(0, $in, 30.0);
printf "f32: %.6f\n", pipeline_length_f32(0, $in, 30.0);
```

```text
f64: 216121.099499
f32: 216121.093750
```

- **Method:** The call goes to the C library, which runs the Rust function.

### `pipeline_diameter`

**In plain words:** Gives the pipe diameter that passes a given flow, for one pipeline formula.

- **Call:** `pipeline_diameter($formula, $input, $q)`. Single precision: `pipeline_diameter_f32($formula, $input, $q)`.
- **Inputs:**
  - `formula` (number, no unit): The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. It is finite and valid.
  - `input` (hash reference, record): The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. It is finite and valid.
  - `q` (number, m^3/s): The volume flow at the standard state. It is finite and valid.
- **Result:** One number: the diameter in metres.
- **Errors:** an input outside its allowed range throws `Error::InvalidInput` (see [Errors](#errors)).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FluidCompressible::NozzlePipeline qw(pipeline_diameter pipeline_diameter_f32);

my $in = { sg => 0.693, t_avg => 277.15, length => 160000.0, diameter => 0.34, p1 => 9000000.0, p2 => 2000000.0, z_avg => 1.0, efficiency => 1.0, viscosity => 1e-05, t_std => 288.7, p_std => 101325.0 };
printf "f64: %.6f\n", pipeline_diameter(0, $in, 30.0);
printf "f32: %.6f\n", pipeline_diameter_f32(0, $in, 30.0);
```

```text
f64: 0.321365
f32: 0.321365
```

- **Method:** The call goes to the C library, which runs the Rust function.

## Measured inputs

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each function also takes a measured input in place of a number. Write `{ value => 2, std_dev => 0.02 }` where the number goes.
Other arguments keep their order and their meaning. A plain number is exact. The call gives a hash reference with the keys
`value`, `std_dev` and `gradient`, and `unavailable` for outputs that have no valid deviation.

Plain call:

```text
my $ratio = isentropic_pressure_ratio( 1.4, 2 );
```

Equivalent measured call:

```text
my $r = isentropic_pressure_ratio( { value => 1.4, std_dev => 0.002 }, { value => 2, std_dev => 0.02 } );
# $r->{value}    7.824449 (the same bits as the plain call)
# $r->{std_dev}  0.243451
# $r->{gradient} [ 1.683995, 12.171365 ] (one entry per input, in argument order)
```

Plain calls do not change. The module looks for a record only after it finds an argument that is not a number. The inputs are
independent, and a temperature deviation is a difference in the unit of the input.

To combine inputs that are correlated, use the gradient with your own covariance matrix. For two inputs with deviations `$sa` and `$sb`
and correlation `$rho`, the variance is
`($g->[0]*$sa)**2 + ($g->[1]*$sb)**2 + 2*$rho*$g->[0]*$g->[1]*$sa*$sb`.

An object of `Math::RiceMath::Uncertain` is an error, because its correlations would be lost. A negative, infinite or NaN `std_dev`
throws `Error::BadStdDev`. When an input is within two deviations of its limit, or of a seam, the call returns the full result
and `carp` gives a `near_limit` warning that names the input. When a seam gives a jump, the affected output is `undef`, its reason
is in `$r->{unavailable}`, and a call with no available output throws `Error::Unavailable`.

## Errors

A function that has no answer throws an object. Its class is under `Math::RiceMath::FluidCompressible::`. Catch it with
`eval`, save `$@` at once, test it with `ref` and `->isa`, and throw again the errors that you do not handle.

| Class | Meaning |
|---|---|
| `Error::InvalidInput` | An input is outside its allowed range. |
| `Error::NoValue` | No answer exists, or it is too large for the number type. |
| `Error::NoConvergence` | The solver did not finish. |
| `Error::NullPointer` | The C library got a null pointer. You should not see this one. |
| `Error::Panic` | The C library caught an internal fault. |
| `Error::UnknownError` | The C library gave a code that the binding does not know. |
| `Error::LibraryNotFound` | The shared C library was not found. |

All of them are subclasses of `Math::RiceMath::FluidCompressible::Error`. A wrong number of arguments is not one of these:
it dies with a normal Carp string.

Fields of the error object:

| Field | Type | Meaning |
|---|---|---|
| `status` | integer | The encoded C error. |
| `kind` | integer | The low eight bits of `status`. |
| `kind_name` | string | The C name of the kind. |
| `position` | integer | The zero-based index of the argument at fault, or -1 when no argument applies. |
| `field` | string | The name of the input of the core library that is at fault. |
| `reason` | string | Why the call failed. |
| `message` | string | The text form of the error. |
| `expected`, `found`, `index`, `expected_value`, `found_value` | number or `undef` | Extra detail. A value is a number only when the C detail marks it as set. Otherwise it is `undef`. |

`Error::LibraryNotFound` has a reason and a kind name, but no status and no detail. Each call owns its detail record, so a
later call does not change an earlier error.

## Number types

- Every input and result is a Perl number. Perl numbers are double-precision floats on a normal Perl build.
- A name without a suffix calculates in f64.
- A name that ends in `_f32` rounds each floating input to f32, calculates in f32 and widens the result exactly to a Perl number.
  The result has about 7 digits.
- `regime` and `branch` accept an integer or a string.
- Inputs must be finite. NaN and infinity give `Error::InvalidInput`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) lists each function that has independent reference values, in f64 and in f32.
The results of the library were compared with a high-precision reference (mpmath at 70 digits), and also with numpy and
scipy. The report states the error as `|result - reference| / (eps * scale)`, where eps is the rounding unit of the
number type. The largest value in the report is 127.9. This is a measured value, not a guarantee.
The Perl tests replay the same checks through the binding, and the f64 and f32 results match the Rust library bit for bit.
The results were not compared with the printed tables of NACA Report 1135 or with another gas-dynamics package.

The batch functions and `batch_kernel` are in the Rust library only.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md) has the full list.

- **Unreleased:** the Perl distribution `Math::RiceMath::FluidCompressible` (version 0.1.2) is in this repository. It has all 50
  functions in f64 and f32 and an error object for each failure. It is not on CPAN. Build it from a checkout, as the Install section shows.
- **0.1.1 for Rust, Python and JavaScript (2026-12-08 to 2026-12-13):** these releases are for other languages. They do not change the Perl page.

## Help

If you find a fault or have a question, open an issue: https://github.com/ricemath/ricemath-fluid-compressible/issues

## Technical notes

This part is for people who maintain the binding.

### Why this route

FFI::Platypus 2.00 calls the existing [C library](c-api.md), so Perl needs no
compiled extension of its own. The Rust core supplies the mathematics and uses
`libm` for transcendental operations. FFI::Platypus is the only runtime dependency
outside the Perl core; tests use Test2::V0. The distribution requires Perl 5.20
or later and the separately built shared C library.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. A passing run ends
with `GATE GREEN`. Perl steps compile every source with `perl -c`, check module
POD with `podchecker`, run `perlcritic` at severity 3 using `perl/.perlcriticrc`,
and compare `perltidy -st` output using `perl/.perltidyrc`.
Lint exceptions must name a policy and a reason:
`## no critic (Policy::Name) -- reason`.

The gate builds the C library and reference results, then runs
`prove -I perl/lib -r perl/t`. Tests use Test2::V0. The fixture replay compares
f64 and f32 result bits, codes and error fields with the Rust core.
`20-docs.t` compares this document's script and output with the running example,
reports mismatches by output line number, and checks every exported name.
`21-dist.t` copies the MANIFEST files to a temporary directory outside the tree,
runs `perl Makefile.PL`, `make distcheck` and `make dist`, and inspects the tarball
for each listed file. It cleans the temporary copy and skips with a reason if
`make` is unavailable. No dist build output is left in the checkout.

Run just the document and dist checks after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

The gate reports missing optional lint tools or Perl dependencies as skipped;
install those tools and dependencies to exercise all Perl checks.

`20-docs.t` runs every Perl example block of this page and compares its output with the text block after it. It also checks
that the long program equals `perl/examples/example.pl` and that every exported name is documented.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
