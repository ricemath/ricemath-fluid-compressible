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
then the output pointer `out` and `rm_comp_error_detail *detail`; regime and shock branch codes are `int32_t`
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
Append `rm_comp_error_detail *detail` to every argument list in the table.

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

| Argument | Kind | Value |
|---|---|---:|
| `regime` | `RM_COMP_SUBSONIC` | 0 |
| `regime` | `RM_COMP_SUPERSONIC` | 1 |
| `branch` | `RM_COMP_WEAK` | 0 |
| `branch` | `RM_COMP_STRONG` | 1 |

The caller chooses the branch; the library never guesses. Any other code gives
`RM_COMP_INVALID_INPUT` with the position of `regime` or `branch` encoded in the return code.

## Status and output rules

| Kind | Value | `rm_comp_status_name` | Meaning |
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

## Error codes and threads

Every computing function returns 0 on success. An error returns
`kind + 256 * (position + 1)`, where `position` is the zero-based position among
all C arguments, including output pointers. If no argument applies, the position
part is zero and the code equals the kind. The kind numbers in the table above
are unchanged. Both floating-point versions use the same encoding.

The core error name is matched exactly against the C argument names; there are
no aliases. An unmatched name gives no position. No value and no convergence
errors have no argument name. Panic returns 5 and an unknown core error returns 6.
A null output returns kind 4 with the output pointer's position.

| Function group | Positions |
|---|---|
| Most functions | `gamma` 0, `mach` / `ratio` / `value` / `nu` / `mach2` 1, `out` 2 |
| `oblique_shock_deflection`, `oblique_shock_downstream_mach` | `gamma` 0, `mach` 1, `beta` 2, `out` 3 |
| `expansion_fan_mach` | `gamma` 0, `mach` 1, `turn` 2, `out` 3 |
| Five functions with `regime` (listed above) | `gamma` 0, `ratio` / `value` 1, `regime` 2, `out` 3 |
| `oblique_shock_wave_angle` | `gamma` 0, `mach` 1, `theta` 2, `branch` 3, `out` 4 |
| `mach_angle` | `mach` 0, `out` 1 |
| `prandtl_meyer_max_angle` | `gamma` 0, `out` 1 |

Decode a returned code with `rm_comp_error_kind(code)` (`code & 255`) and
`rm_comp_error_kind_name(code)` (a static kind name). The position is
`(code >> 8) - 1`; -1 means no argument. For example, code 513 means kind 1,
`invalid_input`, at position 1. The position identifies the argument in the
function's declaration. The caller-owned detail struct supplies the reason text alongside the code.

The C library stores no error state. A code can be decoded on any thread,
after any number of later calls. Concurrent calls with separate output storage
need no shared error-state lock.

`const char *rm_comp_status_name(int32_t status)` still takes a kind alone.
Both name functions return a static, zero-terminated string; an unrecognized
kind gives `unknown`. `const char *rm_comp_version(void)` returns the core crate
version in the same form. Do not free or modify these strings.

## Error details

All 100 computing functions take `rm_comp_error_detail *detail` last.
A null `detail` is allowed and never changes the return code.
The four functions `rm_comp_status_name`, `rm_comp_error_kind`,
`rm_comp_error_kind_name` and `rm_comp_version` have no detail argument.

The C struct has size 208 bytes and this layout:

| Type | Field | Offset (bytes) |
|---|---|---:|
| `int32_t` | `code` | 0 |
| `uint32_t` | `set` | 4 |
| `uint64_t` | `expected` | 8 |
| `uint64_t` | `found` | 16 |
| `uint64_t` | `index` | 24 |
| `double` | `expected_value` | 32 |
| `double` | `found_value` | 40 |
| `char[32]` | `field` | 48 |
| `char[128]` | `reason` | 80 |

`set` uses `RM_COMP_DETAIL_EXPECTED` (1), `RM_COMP_DETAIL_FOUND` (2),
`RM_COMP_DETAIL_INDEX` (4), `RM_COMP_DETAIL_EXPECTED_VALUE` (8) and
`RM_COMP_DETAIL_FOUND_VALUE` (16) to mark valid number fields.
No core error of this library has a number: `set` and all number fields are 0.
`code` equals the return code. Its position identifies the C argument;
`field` gives the core error name, even if it does not match a C argument.
A null `out` gives field `out` and reason `the pointer is null`.
A caught panic gives an empty field and reason `the library had an internal error`.
The text arrays hold NUL-terminated UTF-8, cut at character boundaries if needed.

Every outcome writes a non-null detail struct; success makes every byte zero.
On success the output is written before the detail struct; on failure the output
is unchanged. Use one aligned, writable struct with exclusive access for each
call in progress. It must not overlap another argument. The library keeps no
stored state or copy of the struct; the caller owns the details after return.

## Example

[capi/examples/example.c](../capi/examples/example.c) calls f64 and f32
functions, selects both regimes and shock branches, and decodes an invalid-input
code. It prints f64 with `%.17g` and f32 with `%.9g`.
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
257 invalid_input 0 gamma: must be finite and greater than 1
```
