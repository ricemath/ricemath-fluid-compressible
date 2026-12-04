# MATLAB and Octave functions

## Status

The unpublished `matlab/` bindings cover all 50 C numerical functions and a version query through one MEX gateway. No
File Exchange or Octave release exists. See [the C API](c-api.md) for domains, status encoding, and error details.

## Build with Octave

Octave 8 or newer, `mkoctfile`, a C compiler, Rust, and Python 3 (standard library only, for the package index) are
needed. From the repository root, the gate builds:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-compressible-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidcompressible_mex
```

The MEX statically links the C library. Add the wrapper, helper, and MEX paths:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

To build and install a local Octave package in the same session:

```matlab
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), which('ricemath_fluidcompressible_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidcompressible');
```

`build_pkg(out_dir, mex_file)` returns the archive path and stages only under an external `out_dir`, leaving only the
archive. It includes the source helper, generated namespace, MEX, DESCRIPTION, INDEX, and both licences (MIT also as
COPYING). Its version must match Cargo.toml. The binary package requires the build platform and Octave ABI. Installation
above uses the normal local prefix; the test uses a temporary prefix and package list, then removes both through
`onCleanup`.

## Build with MATLAB

Build the static C library with the cargo command above. For MATLAB on Linux, from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_compressible_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidcompressible_mex');
```

Use the same three `addpath` directories. Build with MATLAB's own `mex`; compiler and system library options depend on
the platform. The gate has no MATLAB licence. `checkcode` is an owner step (D54). The package builder is Octave-only.

## API

In the table, `fc` abbreviates `ricemath.fluidcompressible`; it is not an alias. Each numerical row also has an `_f32` C
export. The gateway handles output/detail pointers; results are numeric arrays `out`. Mach, gamma, and ratios are
dimensionless; angles are radians. Real floating arrays broadcast by singleton expansion. Any `single` input selects f32
and `single` output; otherwise output is `double`. Integer and complex arrays are rejected. Scalar double integer codes
`regime` and `branch` select 0 (subsonic/weak) or 1 (supersonic/strong). See [the function index](../README.md#function-
index) and [specifications](../spec/) for domains.

| C export (also `_f32`) | MATLAB call | Arguments in order | Result fields / value |
|---|---|---|---|
| `rm_comp_isentropic_temperature_ratio` | `fc.isentropic_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T0/T (1) |
| `rm_comp_isentropic_pressure_ratio` | `fc.isentropic_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p (1) |
| `rm_comp_isentropic_density_ratio` | `fc.isentropic_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho0/rho (1) |
| `rm_comp_isentropic_area_ratio` | `fc.isentropic_area_ratio(gamma, mach)` | `gamma, mach` | `out`: A/A* (1) |
| `rm_comp_isentropic_mach_from_temperature_ratio` | `fc.isentropic_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from T0/T (1) |
| `rm_comp_isentropic_mach_from_pressure_ratio` | `fc.isentropic_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p0/p (1) |
| `rm_comp_isentropic_mach_from_density_ratio` | `fc.isentropic_mach_from_density_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from rho0/rho (1) |
| `rm_comp_isentropic_mach_from_area_ratio` | `fc.isentropic_mach_from_area_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from A/A* (1) |
| `rm_comp_normal_shock_mach` | `fc.normal_shock_mach(gamma, mach)` | `gamma, mach` | `out`: Downstream Mach M2 (1) |
| `rm_comp_normal_shock_pressure_ratio` | `fc.normal_shock_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p2/p1 (1) |
| `rm_comp_normal_shock_density_ratio` | `fc.normal_shock_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho2/rho1 (1) |
| `rm_comp_normal_shock_temperature_ratio` | `fc.normal_shock_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T2/T1 (1) |
| `rm_comp_normal_shock_total_pressure_ratio` | `fc.normal_shock_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p02/p01 (1) |
| `rm_comp_normal_shock_pitot_ratio` | `fc.normal_shock_pitot_ratio(gamma, mach)` | `gamma, mach` | `out`: p02/p1 (Pitot ratio) (1) |
| `rm_comp_oblique_shock_deflection` | `fc.oblique_shock_deflection(gamma, mach, beta)` | `gamma, mach, beta` | `out`: Deflection theta from beta (rad) |
| `rm_comp_oblique_shock_downstream_mach` | `fc.oblique_shock_downstream_mach(gamma, mach, beta)` | `gamma, mach, beta` | `out`: Downstream Mach from beta (1) |
| `rm_comp_oblique_shock_max_deflection` | `fc.oblique_shock_max_deflection(gamma, mach)` | `gamma, mach` | `out`: Maximum deflection theta (rad) |
| `rm_comp_oblique_shock_max_deflection_wave_angle` | `fc.oblique_shock_max_deflection_wave_angle(gamma, mach)` | `gamma, mach` | `out`: Wave angle at maximum deflection (rad) |
| `rm_comp_oblique_shock_sonic_wave_angle` | `fc.oblique_shock_sonic_wave_angle(gamma, mach)` | `gamma, mach` | `out`: Wave angle at M2 = 1 (rad) |
| `rm_comp_oblique_shock_sonic_deflection` | `fc.oblique_shock_sonic_deflection(gamma, mach)` | `gamma, mach` | `out`: Deflection at M2 = 1 (rad) |
| `rm_comp_prandtl_meyer_angle` | `fc.prandtl_meyer_angle(gamma, mach)` | `gamma, mach` | `out`: Prandtl-Meyer angle nu(M) (rad) |
| `rm_comp_prandtl_meyer_max_angle` | `fc.prandtl_meyer_max_angle(gamma)` | `gamma` | `out`: Maximum nu as Mach tends to infinity (rad) |
| `rm_comp_prandtl_meyer_mach` | `fc.prandtl_meyer_mach(gamma, nu)` | `gamma, nu` | `out`: Mach from nu (1) |
| `rm_comp_expansion_fan_mach` | `fc.expansion_fan_mach(gamma, mach, turn)` | `gamma, mach, turn` | `out`: Mach after an expansion turn (1) |
| `rm_comp_mach_angle` | `fc.mach_angle(mach)` | `mach` | `out`: Mach angle (rad) |
| `rm_comp_fanno_temperature_ratio` | `fc.fanno_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T/T* (1) |
| `rm_comp_fanno_pressure_ratio` | `fc.fanno_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p/p* (1) |
| `rm_comp_fanno_density_ratio` | `fc.fanno_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho/rho* (1) |
| `rm_comp_fanno_velocity_ratio` | `fc.fanno_velocity_ratio(gamma, mach)` | `gamma, mach` | `out`: V/V* (1) |
| `rm_comp_fanno_total_pressure_ratio` | `fc.fanno_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p0* (1) |
| `rm_comp_fanno_friction_parameter` | `fc.fanno_friction_parameter(gamma, mach)` | `gamma, mach` | `out`: 4 f L* / D (Fanning factor f) (1) |
| `rm_comp_rayleigh_pressure_ratio` | `fc.rayleigh_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p/p* (1) |
| `rm_comp_rayleigh_temperature_ratio` | `fc.rayleigh_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T/T* (1) |
| `rm_comp_rayleigh_density_ratio` | `fc.rayleigh_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho/rho* (1) |
| `rm_comp_rayleigh_velocity_ratio` | `fc.rayleigh_velocity_ratio(gamma, mach)` | `gamma, mach` | `out`: V/V* (1) |
| `rm_comp_rayleigh_total_temperature_ratio` | `fc.rayleigh_total_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T0/T0* (1) |
| `rm_comp_rayleigh_total_pressure_ratio` | `fc.rayleigh_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p0* (1) |
| `rm_comp_normal_shock_mach_from_pressure_ratio` | `fc.normal_shock_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from p2/p1 (1) |
| `rm_comp_normal_shock_mach_from_density_ratio` | `fc.normal_shock_mach_from_density_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from rho2/rho1 (1) |
| `rm_comp_normal_shock_mach_from_temperature_ratio` | `fc.normal_shock_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from T2/T1 (1) |
| `rm_comp_normal_shock_mach_from_total_pressure_ratio` | `fc.normal_shock_mach_from_total_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from p02/p01 (1) |
| `rm_comp_normal_shock_mach_from_downstream_mach` | `fc.normal_shock_mach_from_downstream_mach(gamma, mach2)` | `gamma, mach2` | `out`: Upstream Mach from M2 (1) |
| `rm_comp_fanno_mach_from_temperature_ratio` | `fc.fanno_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from T/T* (1) |
| `rm_comp_fanno_mach_from_pressure_ratio` | `fc.fanno_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p/p* (1) |
| `rm_comp_rayleigh_mach_from_pressure_ratio` | `fc.rayleigh_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p/p* (1) |
| `rm_comp_fanno_mach_from_friction_parameter` | `fc.fanno_mach_from_friction_parameter(gamma, value, regime)` | `gamma, value, regime` | `out`: Mach from 4 f L* / D (1) |
| `rm_comp_fanno_mach_from_total_pressure_ratio` | `fc.fanno_mach_from_total_pressure_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from p0/p0* (1) |
| `rm_comp_rayleigh_mach_from_total_temperature_ratio` | `fc.rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from T0/T0* (1) |
| `rm_comp_rayleigh_mach_from_total_pressure_ratio` | `fc.rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from p0/p0* (1) |
| `rm_comp_oblique_shock_wave_angle` | `fc.oblique_shock_wave_angle(gamma, mach, theta, branch)` | `gamma, mach, theta, branch` | `out`: Wave angle beta from theta (weak or strong) (rad) |
| `rm_comp_version` (no f32 partner) | `fc.version()` | none | version text |

C helpers `rm_comp_status_name`, `rm_comp_error_kind`, and `rm_comp_error_kind_name` have no MATLAB functions; the error
struct provides their decoded information.

There are two numerical output forms:

- `out = ricemath.fluidcompressible.<function>(...)` raises a C error as
  `ricemath:fluidcompressible:<kind>` with the core reason text.
- `[out, err] = ricemath.fluidcompressible.<function>(...)` returns `err = []`
  on success. A C error gives `out = []` and a scalar error struct. For an array,
  the first failing element aborts the call; no partial numeric array is returned.

Error fields are `status` (encoded code), `kind_name`, `position` (zero-based C argument, or -1), `field` (core input
name), `reason`, `message`, and `set` (detail presence bits). Optional `expected`, `found`, and `index` are `uint64`
fields, present when bits 1, 2, and 4 are set. Optional `expected_value` and `found_value` are double fields, present
when bits 8 and 16 are set. Status, position, and set are double scalars. Kinds are `invalid_input`, `no_value`,
`no_convergence`, `null_pointer`, `panic`, and `unknown_error`. For example an invalid gamma returns code 257 and
position 0. Binding input errors still throw in the two-output form: `invalid_argument` for bad wrapper types and
gateway argument errors, with prefix `ricemath:fluidcompressible:`. Incompatible array sizes raise the host's shape
error.

## Bits

Numerical operations run in Rust through the C ABI; transcendental math uses `libm`. Octave replays every fixture row
against native Rust bits, status, and details: 6,653 f64 and 6,609 f32 rows, including errors. Single inputs round
before the call. Example `%.12g` is display formatting; see [measured bounds](validation-report.json).

## Lint and tests

Run `nice -n 10 tools/gate.sh`; its last line must be `GATE GREEN`. It runs `python3 -I tools/matlab/gen_mex.py
--check`, miss_hit `mh_style`, `mh_lint`, and `mh_metric --ci` on `matlab/`, plus gateway GCC and available clang-
tidy/cppcheck. Generated files are checked by regeneration. Lint exceptions require `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the MEX and native Rust fixture replay, sets `RICEMATH_FLUID_COMPRESSIBLE_RESULTS` to the generated
replay TSV, and runs:

```sh
RICEMATH_FLUID_COMPRESSIBLE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` via Octave `%!test` blocks. `test_docs.m` checks the script, all
`--list` functions, and each output line; a mutation test verifies rejection with a line number. `test_pkg.m` builds,
installs, loads, calls, and uninstalls with temporary settings in a child process. It removes checkout wrapper/MEX paths
before loading, then cleans up. New tests finish in under one minute.

## Example

The checked script is [matlab/examples/example.m](../matlab/examples/example.m):

```matlab
% Perfect-gas flow through the C library. Angles are in radians.
% Copyright (c) 2026 Kevin J. Rice
fprintf('T0/T = %.12g\n', ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2));
fprintf('Shock M2 = %.12g\n', ricemath.fluidcompressible.normal_shock_mach(1.4, 2));
fprintf('Prandtl-Meyer angle = %.12g\n', ricemath.fluidcompressible.prandtl_meyer_angle(1.4, 2));
fprintf('Fanno p/p* = %.12g\n', ricemath.fluidcompressible.fanno_pressure_ratio(1.4, 2));
fprintf('Rayleigh T0/T0* = %.12g\n', ...
        ricemath.fluidcompressible.rayleigh_total_temperature_ratio(1.4, 2));
[result, err] = ricemath.fluidcompressible.isentropic_temperature_ratio(0.5, 2);
fprintf('Error: %.12g %s (%s)\n', err.status, err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
T0/T = 1.8
Shock M2 = 0.57735026919
Prandtl-Meyer angle = 0.460413682083
Fanno p/p* = 0.408248290464
Rayleigh T0/T0* = 0.793388429752
Error: 257 invalid_input (invalid input gamma: must be finite and greater than 1)
```
