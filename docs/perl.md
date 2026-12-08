# Perl bindings

## Status

The distribution `Math::RiceMath::FluidCompressible` lives in [perl/](../perl/).
Version 0.1.1 is not on CPAN. It exposes all 50 perfect-gas compressible-flow
functions in f64 and f32. No CPAN upload is part of the gate.

## Why this route

FFI::Platypus 2.00 calls the existing [C library](c-api.md), so Perl needs no
compiled extension of its own. The Rust core supplies the mathematics and uses
`libm` for transcendental operations. FFI::Platypus is the only runtime dependency
outside the Perl core; tests use Test2::V0. The distribution requires Perl 5.20
or later and the separately built shared C library.

## Setup

Install FFI::Platypus 2.00 or later and Test2::V0 in your Perl environment.
From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-compressible-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader defaults to `target/release/libricemath_fluid_compressible_capi.so`
under this checkout, or the `.dylib` file on macOS. Set
`RICEMATH_FLUID_COMPRESSIBLE_LIB` to the shared library's full path to override
that default before loading the module:

```sh
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
perl -Iperl/lib perl/examples/example.pl
```

An explicit path must exist; it does not fall back to the default. The FFI
object and functions are cached at module load. Changing the variable afterward
does not switch the library. A missing library throws `Error::LibraryNotFound`.
`$Math::RiceMath::FluidCompressible::VERSION` is the binding version.

To install the Perl files locally, run `perl Makefile.PL`, `make`, and
`make install` inside `perl/`, with your usual MakeMaker installation prefix.
The dist tarball contains Perl files, not the C library; installed copies need
the explicit library path. Building or testing the dist does not publish it.

## API

Functions are free functions, imported explicitly with
`use Math::RiceMath::FluidCompressible qw(function_name);`. Nothing is exported
by default. Every name in `@EXPORT_OK` appears below. Arguments are positional
and their count is checked before the C call. Each function returns one Perl
number or throws an exception. Unsuffixed names use f64. Names ending `_f32`
round floating inputs to f32, compute in f32, and widen the result exactly to
a Perl number. Use a Perl build with double-precision numbers for equal-bit replay.

Mach numbers, gamma and ratios have no units; all angles are in radians.
`gamma` must be finite and greater than 1. Inputs must be finite and satisfy
the domains in the [function index](../README.md#function-index) and [specs](../spec/).
A star denotes the sonic state of the same Fanno or Rayleigh flow; index 0 denotes
stagnation quantities. For shock ratios, 1 is upstream and 2 is downstream.
The Fanno friction parameter uses the Fanning factor f (the Darcy factor is 4 f).

For `regime`, pass 0 or `'subsonic'`, or 1 or `'supersonic'`. For `branch`,
pass 0 or `'weak'`, or 1 or `'strong'`. Names are case insensitive. The caller
chooses the branch. `ratio` and `value` refer to the corresponding forward
relation; `mach2` is the downstream Mach number, `nu` the Prandtl–Meyer angle,
`beta` the wave angle, `theta` the deflection, and `turn` the expansion angle.

| Function (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `isentropic_temperature_ratio`, `isentropic_temperature_ratio_f32` | `(gamma, mach)` | T0/T |
| `isentropic_pressure_ratio`, `isentropic_pressure_ratio_f32` | `(gamma, mach)` | p0/p |
| `isentropic_density_ratio`, `isentropic_density_ratio_f32` | `(gamma, mach)` | rho0/rho |
| `isentropic_area_ratio`, `isentropic_area_ratio_f32` | `(gamma, mach)` | A/A* |
| `fanno_temperature_ratio`, `fanno_temperature_ratio_f32` | `(gamma, mach)` | T/T* |
| `fanno_pressure_ratio`, `fanno_pressure_ratio_f32` | `(gamma, mach)` | p/p* |
| `fanno_density_ratio`, `fanno_density_ratio_f32` | `(gamma, mach)` | rho/rho* |
| `fanno_velocity_ratio`, `fanno_velocity_ratio_f32` | `(gamma, mach)` | V/V* |
| `fanno_total_pressure_ratio`, `fanno_total_pressure_ratio_f32` | `(gamma, mach)` | p0/p0* |
| `fanno_friction_parameter`, `fanno_friction_parameter_f32` | `(gamma, mach)` | 4 f L* / D |
| `fanno_mach_from_friction_parameter`, `fanno_mach_from_friction_parameter_f32` | `(gamma, value, regime)` | Mach number |
| `fanno_mach_from_total_pressure_ratio`, `fanno_mach_from_total_pressure_ratio_f32` | `(gamma, ratio, regime)` | Mach number |
| `fanno_mach_from_temperature_ratio`, `fanno_mach_from_temperature_ratio_f32` | `(gamma, ratio)` | Mach number |
| `fanno_mach_from_pressure_ratio`, `fanno_mach_from_pressure_ratio_f32` | `(gamma, ratio)` | Mach number |
| `isentropic_mach_from_temperature_ratio`, `isentropic_mach_from_temperature_ratio_f32` | `(gamma, ratio)` | Mach number |
| `isentropic_mach_from_pressure_ratio`, `isentropic_mach_from_pressure_ratio_f32` | `(gamma, ratio)` | Mach number |
| `isentropic_mach_from_density_ratio`, `isentropic_mach_from_density_ratio_f32` | `(gamma, ratio)` | Mach number |
| `isentropic_mach_from_area_ratio`, `isentropic_mach_from_area_ratio_f32` | `(gamma, ratio, regime)` | Mach number |
| `normal_shock_mach`, `normal_shock_mach_f32` | `(gamma, mach)` | Downstream Mach number |
| `normal_shock_pressure_ratio`, `normal_shock_pressure_ratio_f32` | `(gamma, mach)` | p2/p1 |
| `normal_shock_density_ratio`, `normal_shock_density_ratio_f32` | `(gamma, mach)` | rho2/rho1 |
| `normal_shock_temperature_ratio`, `normal_shock_temperature_ratio_f32` | `(gamma, mach)` | T2/T1 |
| `normal_shock_total_pressure_ratio`, `normal_shock_total_pressure_ratio_f32` | `(gamma, mach)` | p02/p01 |
| `normal_shock_pitot_ratio`, `normal_shock_pitot_ratio_f32` | `(gamma, mach)` | p02/p1 |
| `normal_shock_mach_from_pressure_ratio`, `normal_shock_mach_from_pressure_ratio_f32` | `(gamma, ratio)` | Upstream Mach number |
| `normal_shock_mach_from_density_ratio`, `normal_shock_mach_from_density_ratio_f32` | `(gamma, ratio)` | Upstream Mach number |
| `normal_shock_mach_from_temperature_ratio`, `normal_shock_mach_from_temperature_ratio_f32` | `(gamma, ratio)` | Upstream Mach number |
| `normal_shock_mach_from_downstream_mach`, `normal_shock_mach_from_downstream_mach_f32` | `(gamma, mach2)` | Upstream Mach number |
| `normal_shock_mach_from_total_pressure_ratio`, `normal_shock_mach_from_total_pressure_ratio_f32` | `(gamma, ratio)` | Upstream Mach number |
| `oblique_shock_deflection`, `oblique_shock_deflection_f32` | `(gamma, mach, beta)` | Deflection theta (rad) |
| `oblique_shock_downstream_mach`, `oblique_shock_downstream_mach_f32` | `(gamma, mach, beta)` | Downstream Mach number |
| `oblique_shock_max_deflection`, `oblique_shock_max_deflection_f32` | `(gamma, mach)` | Maximum deflection theta (rad) |
| `oblique_shock_max_deflection_wave_angle`, `oblique_shock_max_deflection_wave_angle_f32` | `(gamma, mach)` | Wave angle beta at maximum deflection (rad) |
| `oblique_shock_sonic_wave_angle`, `oblique_shock_sonic_wave_angle_f32` | `(gamma, mach)` | Wave angle beta at downstream Mach 1 (rad) |
| `oblique_shock_sonic_deflection`, `oblique_shock_sonic_deflection_f32` | `(gamma, mach)` | Deflection theta at downstream Mach 1 (rad) |
| `oblique_shock_wave_angle`, `oblique_shock_wave_angle_f32` | `(gamma, mach, theta, branch)` | Wave angle beta (rad) |
| `prandtl_meyer_angle`, `prandtl_meyer_angle_f32` | `(gamma, mach)` | Prandtl–Meyer angle nu (rad) |
| `prandtl_meyer_max_angle`, `prandtl_meyer_max_angle_f32` | `(gamma)` | Limiting nu as Mach tends to infinity (rad) |
| `prandtl_meyer_mach`, `prandtl_meyer_mach_f32` | `(gamma, nu)` | Mach number from nu |
| `expansion_fan_mach`, `expansion_fan_mach_f32` | `(gamma, mach, turn)` | Mach number after expansion by turn |
| `mach_angle`, `mach_angle_f32` | `(mach)` | Mach angle (rad) |
| `rayleigh_pressure_ratio`, `rayleigh_pressure_ratio_f32` | `(gamma, mach)` | p/p* |
| `rayleigh_temperature_ratio`, `rayleigh_temperature_ratio_f32` | `(gamma, mach)` | T/T* |
| `rayleigh_density_ratio`, `rayleigh_density_ratio_f32` | `(gamma, mach)` | rho/rho* |
| `rayleigh_velocity_ratio`, `rayleigh_velocity_ratio_f32` | `(gamma, mach)` | V/V* |
| `rayleigh_total_temperature_ratio`, `rayleigh_total_temperature_ratio_f32` | `(gamma, mach)` | T0/T0* |
| `rayleigh_total_pressure_ratio`, `rayleigh_total_pressure_ratio_f32` | `(gamma, mach)` | p0/p0* |
| `rayleigh_mach_from_total_temperature_ratio`, `rayleigh_mach_from_total_temperature_ratio_f32` | `(gamma, ratio, regime)` | Mach number |
| `rayleigh_mach_from_total_pressure_ratio`, `rayleigh_mach_from_total_pressure_ratio_f32` | `(gamma, ratio, regime)` | Mach number |
| `rayleigh_mach_from_pressure_ratio`, `rayleigh_mach_from_pressure_ratio_f32` | `(gamma, ratio)` | Mach number |

## Errors

Computing functions throw objects derived from
`Math::RiceMath::FluidCompressible::Error`. Catch with `eval`, save `$@`
immediately, then check `ref` and `->isa` as in the example. Rethrow errors you
do not handle. The subclasses are `Error::InvalidInput`, `Error::NoValue`,
`Error::NoConvergence`, `Error::NullPointer`, `Error::Panic`,
`Error::UnknownError`, and `Error::LibraryNotFound`, all under the module's
namespace. Incorrect Perl argument counts throw a normal Carp string error.

`status` is the encoded C error, `kind` its low eight bits, and `kind_name`
its C name. `position` is the zero-based C argument index, or -1 when no argument
applies. `field` is the core input name and `reason` explains the failure.
`message` is the string representation. `expected`, `found`, `index`,
`expected_value` and `found_value` are numbers only when marked set in the C
detail, otherwise `undef`. Library-not-found errors have a reason and kind name
but no C status or detail. See [C error details](c-api.md#error-details).
Each call owns a separate detail record, so later calls preserve earlier errors.

## Lint and tests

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

## Example

[perl/examples/example.pl](../perl/examples/example.pl) makes five typical
calls, including a branch choice and f32 calculation, then catches an invalid
input. Run it with `perl -Iperl/lib perl/examples/example.pl` from the root.
The test keeps the script below identical to that file.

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
