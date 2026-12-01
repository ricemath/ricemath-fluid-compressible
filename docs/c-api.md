# C library

`capi/` is a thin C layer over the Rust crate `ricemath-fluid-compressible`.
It has no formula of its own: each successful result has the bits of the Rust
result for the same input type and values. All 50 functions have both f64 and
f32 entry points. The C library is not published.

## Build and link on Linux

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
```

Include `ricemath_fluid_compressible.h` from `capi/include`. For a C99 program
`prog.c`, link the static library with:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o prog
./prog
```

For the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_compressible_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The C library uses Rust `std`; a `no_std` C library build for microcontrollers
is not made yet. The core Rust crate supports `no_std`.

## Names, arguments and units

An f64 entry point is named `rm_comp_<function>` and uses C `double`.
Its f32 partner ends in `_f32` and uses C `float` for every floating input and
for `*out`. Both return `int32_t`. Arguments follow the Rust function's order,
then the output pointer `out`; regime and shock branch codes are `int32_t`
in both versions. `mach_angle` has no `gamma` argument.

Ratios have no unit. All angles (`beta`, `theta`, `nu`, `turn`, and angle
results) are in radians. Mach numbers and `gamma` have no unit.
The Fanno friction parameter is `4 f L* / D`, with the Fanning factor `f`.
See [the Rust function table](../README.md#functions) and [specs](../spec/)
for the physical meanings and domains.

The table lists all 50 functions by Rust module with their f64 C arguments.
For **each row**, the `_f32` function takes the same arguments in the same order,
with every `double` replaced by `float` (including `double *out` to `float *out`);
the integer arguments stay `int32_t`. Thus the table describes all 100 compute
entry points declared in [the header](../capi/include/ricemath_fluid_compressible.h).

| Module | f64 C function (append `_f32` for f32) | C arguments (f64) |
|---|---|---|
| `fanno` | `rm_comp_fanno_temperature_ratio` | `double gamma, double mach, double *out` |
| `fanno` | `rm_comp_fanno_pressure_ratio` | `double gamma, double mach, double *out` |
| `fanno` | `rm_comp_fanno_density_ratio` | `double gamma, double mach, double *out` |
| `fanno` | `rm_comp_fanno_velocity_ratio` | `double gamma, double mach, double *out` |
| `fanno` | `rm_comp_fanno_total_pressure_ratio` | `double gamma, double mach, double *out` |
| `fanno` | `rm_comp_fanno_friction_parameter` | `double gamma, double mach, double *out` |
| `fanno_inverse` | `rm_comp_fanno_mach_from_temperature_ratio` | `double gamma, double ratio, double *out` |
| `fanno_inverse` | `rm_comp_fanno_mach_from_pressure_ratio` | `double gamma, double ratio, double *out` |
| `fanno_inverse` | `rm_comp_fanno_mach_from_friction_parameter` | `double gamma, double value, int32_t regime, double *out` |
| `fanno_inverse` | `rm_comp_fanno_mach_from_total_pressure_ratio` | `double gamma, double ratio, int32_t regime, double *out` |
| `isentropic` | `rm_comp_isentropic_temperature_ratio` | `double gamma, double mach, double *out` |
| `isentropic` | `rm_comp_isentropic_pressure_ratio` | `double gamma, double mach, double *out` |
| `isentropic` | `rm_comp_isentropic_density_ratio` | `double gamma, double mach, double *out` |
| `isentropic` | `rm_comp_isentropic_area_ratio` | `double gamma, double mach, double *out` |
| `isentropic_inverse` | `rm_comp_isentropic_mach_from_temperature_ratio` | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | `rm_comp_isentropic_mach_from_pressure_ratio` | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | `rm_comp_isentropic_mach_from_density_ratio` | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | `rm_comp_isentropic_mach_from_area_ratio` | `double gamma, double ratio, int32_t regime, double *out` |
| `normal_shock` | `rm_comp_normal_shock_mach` | `double gamma, double mach, double *out` |
| `normal_shock` | `rm_comp_normal_shock_pressure_ratio` | `double gamma, double mach, double *out` |
| `normal_shock` | `rm_comp_normal_shock_density_ratio` | `double gamma, double mach, double *out` |
| `normal_shock` | `rm_comp_normal_shock_temperature_ratio` | `double gamma, double mach, double *out` |
| `normal_shock` | `rm_comp_normal_shock_total_pressure_ratio` | `double gamma, double mach, double *out` |
| `normal_shock` | `rm_comp_normal_shock_pitot_ratio` | `double gamma, double mach, double *out` |
| `normal_shock_inverse` | `rm_comp_normal_shock_mach_from_pressure_ratio` | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | `rm_comp_normal_shock_mach_from_density_ratio` | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | `rm_comp_normal_shock_mach_from_temperature_ratio` | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | `rm_comp_normal_shock_mach_from_total_pressure_ratio` | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | `rm_comp_normal_shock_mach_from_downstream_mach` | `double gamma, double mach2, double *out` |
| `oblique` | `rm_comp_oblique_shock_deflection` | `double gamma, double mach, double beta, double *out` |
| `oblique` | `rm_comp_oblique_shock_downstream_mach` | `double gamma, double mach, double beta, double *out` |
| `oblique` | `rm_comp_oblique_shock_max_deflection` | `double gamma, double mach, double *out` |
| `oblique` | `rm_comp_oblique_shock_max_deflection_wave_angle` | `double gamma, double mach, double *out` |
| `oblique` | `rm_comp_oblique_shock_sonic_wave_angle` | `double gamma, double mach, double *out` |
| `oblique` | `rm_comp_oblique_shock_sonic_deflection` | `double gamma, double mach, double *out` |
| `oblique_wave` | `rm_comp_oblique_shock_wave_angle` | `double gamma, double mach, double theta, int32_t branch, double *out` |
| `prandtl_meyer` | `rm_comp_prandtl_meyer_angle` | `double gamma, double mach, double *out` |
| `prandtl_meyer` | `rm_comp_prandtl_meyer_max_angle` | `double gamma, double *out` |
| `prandtl_meyer` | `rm_comp_prandtl_meyer_mach` | `double gamma, double nu, double *out` |
| `prandtl_meyer` | `rm_comp_expansion_fan_mach` | `double gamma, double mach, double turn, double *out` |
| `prandtl_meyer` | `rm_comp_mach_angle` | `double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_pressure_ratio` | `double gamma, double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_temperature_ratio` | `double gamma, double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_density_ratio` | `double gamma, double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_velocity_ratio` | `double gamma, double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_total_temperature_ratio` | `double gamma, double mach, double *out` |
| `rayleigh` | `rm_comp_rayleigh_total_pressure_ratio` | `double gamma, double mach, double *out` |
| `rayleigh_inverse` | `rm_comp_rayleigh_mach_from_pressure_ratio` | `double gamma, double ratio, double *out` |
| `rayleigh_inverse` | `rm_comp_rayleigh_mach_from_total_temperature_ratio` | `double gamma, double ratio, int32_t regime, double *out` |
| `rayleigh_inverse` | `rm_comp_rayleigh_mach_from_total_pressure_ratio` | `double gamma, double ratio, int32_t regime, double *out` |

## Regime and shock branch codes

| Argument | Code | Value |
|---|---|---:|
| `regime` | `RM_COMP_SUBSONIC` | 0 |
| `regime` | `RM_COMP_SUPERSONIC` | 1 |
| `branch` | `RM_COMP_WEAK` | 0 |
| `branch` | `RM_COMP_STRONG` | 1 |

The caller chooses the branch; the library never guesses. Any other code gives
`RM_COMP_INVALID_INPUT` with `name` set to `regime` or `branch`.

## Status and output rules

| Code | Value | `rm_comp_status_name` | Meaning |
|---|---:|---|---|
| `RM_COMP_OK` | 0 | `ok` | Success |
| `RM_COMP_INVALID_INPUT` | 1 | `invalid_input` | An input is outside its domain |
| `RM_COMP_NO_VALUE` | 2 | `no_value` | No finite value exists for the inputs |
| `RM_COMP_NO_CONVERGENCE` | 3 | `no_convergence` | The solver did not converge |
| `RM_COMP_NULL_POINTER` | 4 | `null_pointer` | The output pointer is null |
| `RM_COMP_PANIC` | 5 | `panic` | The core call panicked |
| `RM_COMP_UNKNOWN_ERROR` | 6 | `unknown_error` | An unrecognized core error variant |

Only status 0 writes `*out`. Every other compute status leaves it unchanged.
A non-null pointer must refer to one aligned, writable value of the correct
type, with exclusive access during the call. The library checks for null;
it cannot validate other pointer errors.

Checks occur in this order: null `out`, regime or branch code if present,
then the Rust inputs in argument order (`gamma` first where present).
Inputs must be finite; `gamma` must exceed 1. Further domain restrictions are
in the specs. A valid input with an unattainable result gives `NO_VALUE`.

Core panics that unwind are caught at the C boundary and return `RM_COMP_PANIC`
without writing the output. A panic configured to abort cannot be caught.
`unsafe` is used only at the C boundary; the core Rust crate forbids unsafe code.

## Error record and threads

The header defines:

```c
typedef struct rm_comp_error {
    int32_t status;
    char name[28];
    char reason[96];
} rm_comp_error;
```

The record is 128 bytes, with field offsets 0, 4 and 32. Texts are cut at
27 bytes for `name` and 95 bytes for `reason`, then terminated with a zero byte.
The remaining bytes are zero-filled.

`int32_t rm_comp_last_error(rm_comp_error *out)` copies the record of the last
compute call of the calling thread. It returns `RM_COMP_OK` for a valid output
pointer and `RM_COMP_NULL_POINTER` for null; neither case changes the record.
A non-null record pointer must be aligned, writable, and exclusively accessible.
Before any compute call the record is all zero. Each compute call replaces it:

- Success clears it to all zero, including `status`.
- Invalid input sets `status`, `name` and `reason`.
- Null output sets `status` and `name` (`out`), leaving `reason` empty.
- No value or no convergence sets `status` and `reason`, leaving `name` empty.
- Panic or unknown error sets `status`, leaving both texts empty.

Error state is local to the calling thread; one thread's call does not change
another thread's record. Retrieve it on the thread that made the compute call.
Concurrent calls with separate output storage need no shared error-state lock.

`const char *rm_comp_status_name(int32_t status)` returns a static,
zero-terminated string; an unrecognized code gives `unknown`.
`const char *rm_comp_version(void)` returns the core crate version in the same
form. Neither changes the error record. Do not free or modify these strings.

## Example

[capi/examples/example.c](../capi/examples/example.c) calls f64 and f32
functions, selects both regimes and shock branches, and reads an invalid-input
record. It prints f64 with `%.17g` and f32 with `%.9g`.
Build and run it from the repository root:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/capi/example
./target/capi/example
```

The gate creates `target/capi`, compiles the example against both static and
shared libraries, and compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
7.8244490668672642
1.68749988
0.57735026918962573
0.72087386148474519
0.37224448620275014
2
0.71465087852608333
1.4426572346584614
0.46041368208269473
1 invalid_input gamma must be finite and greater than 1
```
