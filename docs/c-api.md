# ricemath-fluid-compressible, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

This page is for the C library `capi/`. It is a static and a shared library with one header. Every function exists for `double` (`f64`) and for `float` (`f32`). The header also works in C++: it has `extern "C"` guards, and it compiles as C++11.

## Install

Build the C library from this repository. You need a Rust toolchain (version 1.85 or newer) and a C99 compiler.

```sh
cargo build --release -p ricemath-fluid-compressible-capi
```

This makes `target/release/libricemath_fluid_compressible_capi.a` (static) and a shared library of the same name in `target/release`. Link a C99 program `prog.c` with the static library like this:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o prog
./prog
```

To use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_compressible_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library records only its short name (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it through an rpath or a standard folder, not through the build folder. Use `-Wl,-rpath,<folder>` or copy the library to a standard folder.

Supported platforms: Linux is checked on every change. The release workflow also builds the static library and runs a C smoke test on macOS (Apple arm64), Windows (x86_64 MSVC) and Linux aarch64. The commands above are for Linux. The C library uses Rust `std`; a build without `std` for microcontrollers does not exist yet.

In your program, write this import line:

```c
#include "ricemath_fluid_compressible.h"
```

The header is [capi/include/ricemath_fluid_compressible.h](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/capi/include/ricemath_fluid_compressible.h). It includes `stdint.h` for you.

## Quick start

Each program below is complete. The text after it is its real output.

### A result

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_fluid_compressible.h"

int main(void)
{
    double ratio = 0.0;
    /* Air (gamma 1.4) at Mach 2: how much higher is the tank pressure? */
    int32_t status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, &ratio, NULL);
    if (status != RM_COMP_OK) {
        printf("error: %s\n", rm_comp_status_name(status));
        return 1;
    }
    printf("p0/p = %.10g\n", ratio);
    return 0;
}
```
```text
p0/p = 7.824449067
```

### An error

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_fluid_compressible.h"

int main(void)
{
    double ratio = 0.0;
    rm_comp_error_detail detail;
    /* gamma 0.9 is not allowed: it must be greater than 1. */
    int32_t status = rm_comp_isentropic_pressure_ratio(0.9, 2.0, &ratio, &detail);
    if (status != RM_COMP_OK) {
        printf("status %d, kind %s, argument position %d\n", (int)status,
               rm_comp_error_kind_name(status), (int)(status >> 8) - 1);
        printf("%s: %s\n", detail.field, detail.reason);
        return 0;
    }
    return 1;
}
```
```text
status 257, kind invalid_input, argument position 0
gamma: must be finite and greater than 1
```

### A larger example

[capi/examples/example.c](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/capi/examples/example.c) calls f64 and f32
functions, selects both regimes and shock branches, and decodes an invalid-input
code. It prints f64 with `%.17g` and f32 with `%.9g`.
Build and run it from the repository root:


Build and run it from the repository root:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/capi/example
./target/capi/example
```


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

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-fluid-compressible/releases

Each archive has one name pattern: `ricemath-fluid-compressible-capi-<version>-<target>.tar.gz`. On Windows the archive is `ricemath-fluid-compressible-capi-<version>-<target>.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

### Archive table

| Archive name stem | Processor | Use |
| --- | --- | --- |
| `ricemath-fluid-compressible-capi-<version>-x86_64-unknown-linux-gnu` | any x86-64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-aarch64-unknown-linux-gnu` | ARM64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-x86_64-apple-darwin` | any x86-64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-aarch64-apple-darwin` | ARM64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-x86_64-pc-windows-msvc` | any x86-64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-aarch64-pc-windows-msvc` | Windows on ARM64 | normal, recommended |
| `ricemath-fluid-compressible-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | optional level build |
| `ricemath-fluid-compressible-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | optional level build |
| `ricemath-fluid-compressible-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | optional level build |
| `ricemath-fluid-compressible-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | optional level build |

Use the normal archive unless you need a level build. The level builds use no fused multiply-add, so the results are bit-equal to the normal archive. A level archive is replayed against the normal results before release. If the build machine has no x86-64-v4 processor, the archive is built and not run, and the release text says so.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows lines such as `x86-64-v3 (supported, searched)`. A program stops on a processor below the level of its archive.

Each archive holds every public header of the library in `include`, the shared and static libraries in `lib`, and the license files. The headers are `ricemath_fluid_compressible.h`, `ricemath_fluid_compressible_x28.h`, `ricemath_fluid_compressible_pipe_flow.h`, `ricemath_fluid_compressible_nozzle_pipeline.h`, `ricemath_fluid_compressible_uncertain.h`, `ricemath_fluid_compressible_uncertain_calls.h` and `ricemath_fluid_compressible_uncertain_x28.h`. Each one compiles alone and with the others in C99 and C++11. The release check fails when a public header is missing from an archive.

Each release also has the file `SHA256SUMS.txt`. Put the archives and this file in one folder. Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Functions

Each function name in the index is a link to its section. Each section also gives the `f32` partner. The section titles use the short name (for example `isentropic_pressure_ratio`). The C name has the prefix `rm_comp_`.

### How a call works

- The f64 function is `rm_comp_<name>` and uses `double`. Its f32 partner ends in `_f32` and uses `float` for every floating input and for `*out`.
- Every function returns `int32_t`: 0 for success, or an error code (see [Errors](#errors)).
- The arguments follow the order of the Rust function, then the output pointer `out`, then `rm_comp_error_detail *detail`. `mach_angle` has no `gamma`.
- `out` must not be null. It must point to one aligned, writable value of the right type that nothing else uses during the call. The caller owns that memory. The library writes `*out` only when it returns 0.
- `detail` may be null. When it is not null, it must point to one aligned, writable `rm_comp_error_detail` that overlaps no other argument. The caller owns it. The library keeps no copy.
- The functions `rm_comp_status_name`, `rm_comp_error_kind_name` and `rm_comp_version` return a static string. Do not free or change it.
- Ratios have no unit. All angles (`beta`, `theta`, `nu`, `turn` and angle results) are in radians. Mach numbers and `gamma` have no unit. The Fanno friction parameter is `4 f L* / D`, with the Fanning friction factor `f`.
- Inputs must be finite. `gamma` must be greater than 1.

Codes for the `regime` and `branch` arguments:

| Argument | Name | Value | Meaning |
|---|---|---:|---|
| `regime` | `RM_COMP_SUBSONIC` | 0 | the answer below Mach 1 |
| `regime` | `RM_COMP_SUPERSONIC` | 1 | the answer above Mach 1 |
| `branch` | `RM_COMP_WEAK` | 0 | the weak shock (the usual one) |
| `branch` | `RM_COMP_STRONG` | 1 | the strong shock |

The caller chooses the branch. The library never guesses. Any other code gives `RM_COMP_INVALID_INPUT` with the position of `regime` or `branch`.

### Index

The `_f32` partner of each function takes the same arguments with every `double` replaced by `float`. Append `rm_comp_error_detail *detail` to each argument list.

| Module | C function | C arguments (f64) |
|---|---|---|
| `fanno` | [`rm_comp_fanno_temperature_ratio`](#fanno_temperature_ratio) | `double gamma, double mach, double *out` |
| `fanno` | [`rm_comp_fanno_pressure_ratio`](#fanno_pressure_ratio) | `double gamma, double mach, double *out` |
| `fanno` | [`rm_comp_fanno_density_ratio`](#fanno_density_ratio) | `double gamma, double mach, double *out` |
| `fanno` | [`rm_comp_fanno_velocity_ratio`](#fanno_velocity_ratio) | `double gamma, double mach, double *out` |
| `fanno` | [`rm_comp_fanno_total_pressure_ratio`](#fanno_total_pressure_ratio) | `double gamma, double mach, double *out` |
| `fanno` | [`rm_comp_fanno_friction_parameter`](#fanno_friction_parameter) | `double gamma, double mach, double *out` |
| `fanno_inverse` | [`rm_comp_fanno_mach_from_temperature_ratio`](#fanno_mach_from_temperature_ratio) | `double gamma, double ratio, double *out` |
| `fanno_inverse` | [`rm_comp_fanno_mach_from_pressure_ratio`](#fanno_mach_from_pressure_ratio) | `double gamma, double ratio, double *out` |
| `fanno_inverse` | [`rm_comp_fanno_mach_from_friction_parameter`](#fanno_mach_from_friction_parameter) | `double gamma, double value, int32_t regime, double *out` |
| `fanno_inverse` | [`rm_comp_fanno_mach_from_total_pressure_ratio`](#fanno_mach_from_total_pressure_ratio) | `double gamma, double ratio, int32_t regime, double *out` |
| `isentropic` | [`rm_comp_isentropic_temperature_ratio`](#isentropic_temperature_ratio) | `double gamma, double mach, double *out` |
| `isentropic` | [`rm_comp_isentropic_pressure_ratio`](#isentropic_pressure_ratio) | `double gamma, double mach, double *out` |
| `isentropic` | [`rm_comp_isentropic_density_ratio`](#isentropic_density_ratio) | `double gamma, double mach, double *out` |
| `isentropic` | [`rm_comp_isentropic_area_ratio`](#isentropic_area_ratio) | `double gamma, double mach, double *out` |
| `isentropic_inverse` | [`rm_comp_isentropic_mach_from_temperature_ratio`](#isentropic_mach_from_temperature_ratio) | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | [`rm_comp_isentropic_mach_from_pressure_ratio`](#isentropic_mach_from_pressure_ratio) | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | [`rm_comp_isentropic_mach_from_density_ratio`](#isentropic_mach_from_density_ratio) | `double gamma, double ratio, double *out` |
| `isentropic_inverse` | [`rm_comp_isentropic_mach_from_area_ratio`](#isentropic_mach_from_area_ratio) | `double gamma, double ratio, int32_t regime, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_mach`](#normal_shock_mach) | `double gamma, double mach, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_pressure_ratio`](#normal_shock_pressure_ratio) | `double gamma, double mach, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_density_ratio`](#normal_shock_density_ratio) | `double gamma, double mach, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_temperature_ratio`](#normal_shock_temperature_ratio) | `double gamma, double mach, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_total_pressure_ratio`](#normal_shock_total_pressure_ratio) | `double gamma, double mach, double *out` |
| `normal_shock` | [`rm_comp_normal_shock_pitot_ratio`](#normal_shock_pitot_ratio) | `double gamma, double mach, double *out` |
| `normal_shock_inverse` | [`rm_comp_normal_shock_mach_from_pressure_ratio`](#normal_shock_mach_from_pressure_ratio) | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | [`rm_comp_normal_shock_mach_from_density_ratio`](#normal_shock_mach_from_density_ratio) | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | [`rm_comp_normal_shock_mach_from_temperature_ratio`](#normal_shock_mach_from_temperature_ratio) | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | [`rm_comp_normal_shock_mach_from_total_pressure_ratio`](#normal_shock_mach_from_total_pressure_ratio) | `double gamma, double ratio, double *out` |
| `normal_shock_inverse` | [`rm_comp_normal_shock_mach_from_downstream_mach`](#normal_shock_mach_from_downstream_mach) | `double gamma, double mach2, double *out` |
| `oblique` | [`rm_comp_oblique_shock_deflection`](#oblique_shock_deflection) | `double gamma, double mach, double beta, double *out` |
| `oblique` | [`rm_comp_oblique_shock_downstream_mach`](#oblique_shock_downstream_mach) | `double gamma, double mach, double beta, double *out` |
| `oblique` | [`rm_comp_oblique_shock_max_deflection`](#oblique_shock_max_deflection) | `double gamma, double mach, double *out` |
| `oblique` | [`rm_comp_oblique_shock_max_deflection_wave_angle`](#oblique_shock_max_deflection_wave_angle) | `double gamma, double mach, double *out` |
| `oblique` | [`rm_comp_oblique_shock_sonic_wave_angle`](#oblique_shock_sonic_wave_angle) | `double gamma, double mach, double *out` |
| `oblique` | [`rm_comp_oblique_shock_sonic_deflection`](#oblique_shock_sonic_deflection) | `double gamma, double mach, double *out` |
| `oblique_wave` | [`rm_comp_oblique_shock_wave_angle`](#oblique_shock_wave_angle) | `double gamma, double mach, double theta, int32_t branch, double *out` |
| `prandtl_meyer` | [`rm_comp_prandtl_meyer_angle`](#prandtl_meyer_angle) | `double gamma, double mach, double *out` |
| `prandtl_meyer` | [`rm_comp_prandtl_meyer_max_angle`](#prandtl_meyer_max_angle) | `double gamma, double *out` |
| `prandtl_meyer` | [`rm_comp_prandtl_meyer_mach`](#prandtl_meyer_mach) | `double gamma, double nu, double *out` |
| `prandtl_meyer` | [`rm_comp_expansion_fan_mach`](#expansion_fan_mach) | `double gamma, double mach, double turn, double *out` |
| `prandtl_meyer` | [`rm_comp_mach_angle`](#mach_angle) | `double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_pressure_ratio`](#rayleigh_pressure_ratio) | `double gamma, double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_temperature_ratio`](#rayleigh_temperature_ratio) | `double gamma, double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_density_ratio`](#rayleigh_density_ratio) | `double gamma, double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_velocity_ratio`](#rayleigh_velocity_ratio) | `double gamma, double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_total_temperature_ratio`](#rayleigh_total_temperature_ratio) | `double gamma, double mach, double *out` |
| `rayleigh` | [`rm_comp_rayleigh_total_pressure_ratio`](#rayleigh_total_pressure_ratio) | `double gamma, double mach, double *out` |
| `rayleigh_inverse` | [`rm_comp_rayleigh_mach_from_pressure_ratio`](#rayleigh_mach_from_pressure_ratio) | `double gamma, double ratio, double *out` |
| `rayleigh_inverse` | [`rm_comp_rayleigh_mach_from_total_temperature_ratio`](#rayleigh_mach_from_total_temperature_ratio) | `double gamma, double ratio, int32_t regime, double *out` |
| `rayleigh_inverse` | [`rm_comp_rayleigh_mach_from_total_pressure_ratio`](#rayleigh_mach_from_total_pressure_ratio) | `double gamma, double ratio, int32_t regime, double *out` |

### `fanno_temperature_ratio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

- **Call:**
  ```c
  int32_t rm_comp_fanno_temperature_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_temperature_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_temperature_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_temperature_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.6666666667
  0 0.666666687
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

- **Call:**
  ```c
  int32_t rm_comp_fanno_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.4082482905
  0 0.408248305
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

- **Call:**
  ```c
  int32_t rm_comp_fanno_density_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_density_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio rho/rho*, the density over the density at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_density_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_density_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.6123724357
  0 0.612372398
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

- **Call:**
  ```c
  int32_t rm_comp_fanno_velocity_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_velocity_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio u/u*, the speed over the speed at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_velocity_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_velocity_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.632993162
  0 1.63299322
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

- **Call:**
  ```c
  int32_t rm_comp_fanno_total_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_total_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_total_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_total_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.6875
  0 1.68749988
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_friction_parameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

- **Call:**
  ```c
  int32_t rm_comp_fanno_friction_parameter(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_friction_parameter_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_friction_parameter(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_friction_parameter_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.3049965026
  0 0.30499655
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `fanno_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

- **Call:**
  ```c
  int32_t rm_comp_fanno_mach_from_temperature_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | T/T*, the temperature over that at Mach 1. | It is finite, above 0 and below (gamma + 1) / 2. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio of 0 or above (gamma + 1) / 2 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_mach_from_temperature_ratio(1.4, 0.9, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_mach_from_temperature_ratio_f32(1.4f, 0.9f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.290994449
  0 1.29099452
  ```
- **Method:** Inverts the closed formula of the temperature ratio.

### `fanno_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:**
  ```c
  int32_t rm_comp_fanno_mach_from_pressure_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p/p*, the pressure over that at Mach 1. | It is finite and above 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio of 0 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_mach_from_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_mach_from_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.532805951
  0 0.53280592
  ```
- **Method:** Inverts the closed formula of the pressure ratio.

### `fanno_mach_from_friction_parameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_fanno_mach_from_friction_parameter(double gamma, double value, int32_t regime, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_mach_from_friction_parameter_f32(float gamma, float value, int32_t regime, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `value` | `double` (`float` in f32) | none | the friction parameter. | It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma. |
  | `regime` | `int32_t` | none | which of the two possible answers you want. | `RM_COMP_SUBSONIC` (0) or `RM_COMP_SUPERSONIC` (1). The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit) on the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or the input value is outside its allowed range (`RM_COMP_INVALID_INPUT`). A supersonic value at or above the limit gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_mach_from_friction_parameter(1.4, 0.3, RM_COMP_SUBSONIC, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_mach_from_friction_parameter_f32(1.4f, 0.3f, RM_COMP_SUBSONIC, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.6591702989
  0 0.65917027
  ```
- **Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fanno_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_fanno_mach_from_total_pressure_ratio(double gamma, double ratio, int32_t regime, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_fanno_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int32_t regime, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 1. |
  | `regime` | `int32_t` | none | which of the two possible answers you want. | `RM_COMP_SUBSONIC` (0) or `RM_COMP_SUPERSONIC` (1). The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit) on the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_fanno_mach_from_total_pressure_ratio(1.4, 1.5, RM_COMP_SUBSONIC, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_fanno_mach_from_total_pressure_ratio_f32(1.4f, 1.5f, RM_COMP_SUBSONIC, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.4302617321
  0 0.430261761
  ```
- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `isentropic_temperature_ratio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_temperature_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_temperature_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio T0/T, the stagnation temperature over the local temperature (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_temperature_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_temperature_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.8
  0 1.79999995
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_pressure_ratio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p0/p, the stagnation pressure over the local pressure (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 7.824449067
  0 7.82444954
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_density_ratio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_density_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_density_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio rho0/rho, the stagnation density over the local density (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_density_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_density_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 4.346916148
  0 4.34691572
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_area_ratio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_area_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_area_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio A/A*, the flow area over the throat area (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_area_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_area_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.6875
  0 1.68749988
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_mach_from_temperature_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | T0/T, the stagnation temperature over the local temperature. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit), at least 0. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_mach_from_temperature_ratio(1.4, 1.8, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_mach_from_temperature_ratio_f32(1.4f, 1.8f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 2
  0 2
  ```
- **Method:** Inverts the closed formula of the temperature ratio.

### `isentropic_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_mach_from_pressure_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p0/p, the stagnation pressure over the local pressure. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit), at least 0. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_mach_from_pressure_ratio(1.4, 7.8, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_mach_from_pressure_ratio_f32(1.4f, 7.8f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.997988006
  0 1.99798799
  ```
- **Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_density_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_mach_from_density_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_mach_from_density_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | rho0/rho, the stagnation density over the local density. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit), at least 0. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_mach_from_density_ratio(1.4, 4.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_mach_from_density_ratio_f32(1.4f, 4.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.924968995
  0 1.92496896
  ```
- **Method:** Inverts the closed formula of the density ratio.

### `isentropic_mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_isentropic_mach_from_area_ratio(double gamma, double ratio, int32_t regime, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isentropic_mach_from_area_ratio_f32(float gamma, float ratio, int32_t regime, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | A/A*, the flow area over the throat area. | It is finite and at least 1. |
  | `regime` | `int32_t` | none | which of the two possible answers you want. | `RM_COMP_SUBSONIC` (0) or `RM_COMP_SUPERSONIC` (1). The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit) on the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_isentropic_mach_from_area_ratio(1.4, 1.6875, RM_COMP_SUBSONIC, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_isentropic_mach_from_area_ratio_f32(1.4f, 1.6875f, RM_COMP_SUBSONIC, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.3722444862
  0 0.372244477
  ```
- **Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normal_shock_mach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio the Mach number after the shock (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.5773502692
  0 0.577350259
  ```
- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_pressure_ratio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p2/p1, the pressure after the shock over the pressure before it (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 4.5
  0 4.5
  ```
- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_density_ratio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_density_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_density_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio rho2/rho1, the density after the shock over the density before it (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_density_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_density_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 2.666666667
  0 2.66666675
  ```
- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_temperature_ratio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_temperature_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_temperature_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio T2/T1, the temperature after the shock over the temperature before it (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_temperature_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_temperature_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.6875
  0 1.68749988
  ```
- **Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normal_shock_total_pressure_ratio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_total_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_total_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_total_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_total_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.7208738615
  0 0.720874071
  ```
- **Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normal_shock_pitot_ratio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_pitot_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_pitot_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_pitot_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_pitot_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 5.640440813
  0 5.64044094
  ```
- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_mach_from_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach_from_pressure_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p2/p1, the pressure after the shock over that before it. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number before the shock (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach_from_pressure_ratio(1.4, 4.5, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_from_pressure_ratio_f32(1.4f, 4.5f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 2
  0 2
  ```
- **Method:** Inverts the closed formula of the pressure ratio.

### `normal_shock_mach_from_density_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach_from_density_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_from_density_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | rho2/rho1, the density after the shock over that before it. | It is finite, at least 1 and below (gamma + 1) / (gamma - 1). |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number before the shock (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio outside the range gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach_from_density_ratio(1.4, 2.5, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_from_density_ratio_f32(1.4f, 2.5f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.889822365
  0 1.88982224
  ```
- **Method:** Inverts the closed formula of the density ratio.

### `normal_shock_mach_from_temperature_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach_from_temperature_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | T2/T1, the temperature after the shock over that before it (absolute temperatures). | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number before the shock (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio below 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach_from_temperature_ratio(1.4, 1.5, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_from_temperature_ratio_f32(1.4f, 1.5f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.757390518
  0 1.75739062
  ```
- **Method:** Inverts the closed formula of the temperature ratio.

### `normal_shock_mach_from_total_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach_from_total_pressure_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p02/p01, the stagnation pressure after the shock over that before it. | It is finite, above 0 and at most 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number before the shock (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio of 0 or above 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach_from_total_pressure_ratio(1.4, 0.8, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(1.4f, 0.8f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.828380985
  0 1.82838142
  ```
- **Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `normal_shock_mach_from_downstream_mach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

- **Call:**
  ```c
  int32_t rm_comp_normal_shock_mach_from_downstream_mach(double gamma, double mach2, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_normal_shock_mach_from_downstream_mach_f32(float gamma, float mach2, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach2` | `double` (`float` in f32) | none | the Mach number after the shock. | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number before the shock (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach2` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A `mach2` outside the interval gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_normal_shock_mach_from_downstream_mach(1.4, 0.6, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_normal_shock_mach_from_downstream_mach_f32(1.4f, 0.6f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.877848713
  0 1.87784874
  ```
- **Method:** Inverts the closed formula of the downstream Mach number.

### `oblique_shock_deflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_deflection(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_deflection_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `beta` | `double` (`float` in f32) | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The flow turning angle (radian). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - An input is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The shock angle is below the Mach angle, so no shock exists (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_deflection(1.4, 2.0, 0.8, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_deflection_f32(1.4f, 2.0f, 0.8f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.2681158166
  0 0.268115789
  ```
- **Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `oblique_shock_downstream_mach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_downstream_mach(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_downstream_mach_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `beta` | `double` (`float` in f32) | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number after the shock (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - An input is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The shock angle is below the Mach angle, so no shock exists (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_downstream_mach(1.4, 2.0, 0.8, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_downstream_mach_f32(1.4f, 2.0f, 0.8f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.430588943
  0 1.43058896
  ```
- **Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `oblique_shock_max_deflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_max_deflection(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_max_deflection_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The largest turning angle (radian). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_max_deflection(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_max_deflection_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.40096377
  0 0.400963724
  ```
- **Method:** Closed formula for the maximum of the turning angle.

### `oblique_shock_max_deflection_wave_angle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_max_deflection_wave_angle(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_max_deflection_wave_angle_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The shock angle (radian) at the largest turn. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_max_deflection_wave_angle(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_max_deflection_wave_angle_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.128686622
  0 1.12868667
  ```
- **Method:** Closed formula for the shock angle at the maximum turn.

### `oblique_shock_sonic_wave_angle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_sonic_wave_angle(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_sonic_wave_angle_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The shock angle (radian) at which the Mach number after the shock is 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_sonic_wave_angle(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_sonic_wave_angle_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.073122177
  0 1.07312214
  ```
- **Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `oblique_shock_sonic_deflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_sonic_deflection(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_sonic_deflection_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The turning angle (radian) at which the Mach number after the shock is 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_sonic_deflection(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_sonic_deflection_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.3962942287
  0 0.396294296
  ```
- **Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `oblique_shock_wave_angle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_oblique_shock_wave_angle(double gamma, double mach, double theta, int32_t branch, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_oblique_shock_wave_angle_f32(float gamma, float mach, float theta, int32_t branch, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `theta` | `double` (`float` in f32) | radian | the angle by which the flow turns. | It is finite and at least 0. |
  | `branch` | `int32_t` | none | which of the two possible shocks you want. | `RM_COMP_WEAK` (0) or `RM_COMP_STRONG` (1). The weak shock is the usual one. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The shock angle (radian) of the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma`, `mach` or `theta` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - `theta` is above the largest turn, so the shock is detached (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_oblique_shock_wave_angle(1.4, 2.0, 0.2, RM_COMP_WEAK, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_oblique_shock_wave_angle_f32(1.4f, 2.0f, 0.2f, RM_COMP_WEAK, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.7146508785
  0 0.714650869
  ```
- **Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `prandtl_meyer_angle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

- **Call:**
  ```c
  int32_t rm_comp_prandtl_meyer_angle(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_prandtl_meyer_angle_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Prandtl-Meyer angle (radian). It is 0 at Mach 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_prandtl_meyer_angle(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_prandtl_meyer_angle_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.4604136821
  0 0.460413694
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `prandtl_meyer_max_angle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

- **Call:**
  ```c
  int32_t rm_comp_prandtl_meyer_max_angle(double gamma, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_prandtl_meyer_max_angle_f32(float gamma, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The limit angle (radian). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is not finite (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_prandtl_meyer_max_angle(1.4, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_prandtl_meyer_max_angle_f32(1.4f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 2.276853164
  0 2.27685332
  ```
- **Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtl_meyer_mach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

- **Call:**
  ```c
  int32_t rm_comp_prandtl_meyer_mach(double gamma, double nu, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_prandtl_meyer_mach_f32(float gamma, float nu, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `nu` | `double` (`float` in f32) | radian | the Prandtl-Meyer angle. | It is finite, at least 0 and below the limit angle. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit), at least 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `nu` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - `nu` is at or above the limit angle (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_prandtl_meyer_mach(1.4, 0.4, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_prandtl_meyer_mach_f32(1.4f, 0.4f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.8764605
  0 1.87646067
  ```
- **Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansion_fan_mach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

- **Call:**
  ```c
  int32_t rm_comp_expansion_fan_mach(double gamma, double mach, double turn, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_expansion_fan_mach_f32(float gamma, float mach, float turn, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the Mach number before the corner. | It is finite and at least 1. |
  | `turn` | `double` (`float` in f32) | radian | the angle of the corner. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number after the corner (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - An input is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_expansion_fan_mach(1.4, 2.0, 0.1, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_expansion_fan_mach_f32(1.4f, 2.0f, 0.1f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 2.214566751
  0 2.21456671
  ```
- **Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `mach_angle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

- **Call:**
  ```c
  int32_t rm_comp_mach_angle(double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_mach_angle_f32(float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach angle (radian). It is pi / 2 at Mach 1. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is not finite (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_mach_angle(2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_mach_angle_f32(2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.5235987756
  0 0.52359879
  ```
- **Method:** The arcsine of one over the Mach number.

### `rayleigh_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.3636363636
  0 0.363636374
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_temperature_ratio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_temperature_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_temperature_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_temperature_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_temperature_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.5289256198
  0 0.528925657
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_density_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_density_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio rho/rho*, the density over the density at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_density_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_density_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.6875
  0 0.68749994
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_velocity_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_velocity_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio u/u*, the speed over the speed at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_velocity_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_velocity_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.454545455
  0 1.4545455
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_temperature_ratio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_total_temperature_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_total_temperature_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_total_temperature_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_total_temperature_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.7933884298
  0 0.793388486
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_total_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_total_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `mach` | `double` (`float` in f32) | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (`RM_COMP_INVALID_INPUT`).
    - To correct: Correct the input that `detail->field` names.
  - The result is too large for the number type (`RM_COMP_NO_VALUE`).
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_total_pressure_ratio(1.4, 2.0, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_total_pressure_ratio_f32(1.4f, 2.0f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 1.503095979
  0 1.50309598
  ```
- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_mach_from_pressure_ratio(double gamma, double ratio, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p/p*, the pressure over that at Mach 1. | It is finite, above 0 and below gamma + 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit). The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio of 0 or at least gamma + 1 gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_mach_from_pressure_ratio(1.4, 1.5, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_mach_from_pressure_ratio_f32(1.4f, 1.5f, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.6546536707
  0 0.654653668
  ```
- **Method:** Inverts the closed formula of the pressure ratio.

### `rayleigh_mach_from_total_temperature_ratio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_mach_from_total_temperature_ratio(double gamma, double ratio, int32_t regime, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(float gamma, float ratio, int32_t regime, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | T0/T0*, the stagnation temperature over that at Mach 1. | It is finite and at least 0. The branch gives the upper limit. |
  | `regime` | `int32_t` | none | which of the two possible answers you want. | `RM_COMP_SUBSONIC` (0) or `RM_COMP_SUPERSONIC` (1). The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit) on the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio outside the range of the branch gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_mach_from_total_temperature_ratio(1.4, 0.8, RM_COMP_SUBSONIC, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(1.4f, 0.8f, RM_COMP_SUBSONIC, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.5830491691
  0 0.583049178
  ```
- **Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleigh_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:**
  ```c
  int32_t rm_comp_rayleigh_mach_from_total_pressure_ratio(double gamma, double ratio, int32_t regime, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int32_t regime, float *out, rm_comp_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` (`float` in f32) | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
  | `ratio` | `double` (`float` in f32) | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 0. The branch gives the range. |
  | `regime` | `int32_t` | none | which of the two possible answers you want. | `RM_COMP_SUBSONIC` (0) or `RM_COMP_SUPERSONIC` (1). The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. |
  | `out` | `double *` (`float *` in f32) | see Result | The place that receives the result. | Not null. Caller owns it. |
  | `detail` | `rm_comp_error_detail *` | none | The place that receives the error detail. | May be null. Caller owns it. |

- **Result:** `int32_t` status. On status 0, `*out` holds the value: The Mach number (no unit) on the branch that you chose. The type is `double` for f64 and `float` for f32. On any other status `*out` does not change.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (`RM_COMP_INVALID_INPUT`). A ratio outside the range of the branch gives `RM_COMP_NO_VALUE`.
    - To correct: Correct the input that `detail->field` names.
    - To correct: Choose inputs for which an answer exists.
  - The solver does not finish (`RM_COMP_NO_CONVERGENCE`).
    - To correct: Check that the inputs are in range. If they are, report the inputs as a fault.
  - `RM_COMP_NULL_POINTER`: `out` is null. To correct: pass a pointer to a variable.
- **Example:** the body of `main` (with `stdio.h`, `stdint.h` and the library header included):

  <!-- c-example -->
  ```c
  double out = 0.0;
  float outf = 0.0f;
  int32_t status = rm_comp_rayleigh_mach_from_total_pressure_ratio(1.4, 1.1, RM_COMP_SUBSONIC, &out, NULL);
  printf("%d %.10g\n", (int)status, out);
  status = rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(1.4f, 1.1f, RM_COMP_SUBSONIC, &outf, NULL);
  printf("%d %.9g\n", (int)status, (double)outf);
  ```
  ```text
  0 0.5346757522
  0 0.534675837
  ```
- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `isothermal_choke_pressure_ratio`

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

- **Call:**
  ```c
  int32_t rm_comp_isothermal_choke_pressure_ratio(double loss, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isothermal_choke_pressure_ratio_f32(float loss, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Pressure ratio p1 / p2* at the top flow, with no unit. A flag is 1.0 or 0.0.
- **Inputs:** Finite `loss >= 0`. Names in order: `loss`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** `loss` is negative or not finite (`Error::InvalidInput`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** Bisection of N + 2 ln r = r^2 - 1 on r.

### `isothermal_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

- **Call:**
  ```c
  int32_t rm_comp_isothermal_mass_flux(double p1, double p2, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isothermal_mass_flux_f32(float p1, float p2, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Mass flux in kg/(m^2 s), the outlet pressure in Pa and the choked flag. A flag is 1.0 or 0.0.
- **Inputs:** Positive finite `p1` (Pa), `p2` (Pa, not above `p1`), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m) and `diameter` (m). Names in order: `p1`, `p2`, `temperature`, `gas_constant`, `friction_factor`, `length`, `diameter`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** An input is invalid (`Error::InvalidInput`) or no result exists (`Error::NoValue`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** G^2 = (p1^2 - p2^2) / (R T (N + 2 ln(p1 / p2))), with the choke limit.

### `isothermal_outlet_pressure`

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

- **Call:**
  ```c
  int32_t rm_comp_isothermal_outlet_pressure(double p1, double mass_flux, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isothermal_outlet_pressure_f32(float p1, float mass_flux, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Outlet pressure in Pa. A flag is 1.0 or 0.0.
- **Inputs:** Positive finite `p1` (Pa), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m), `diameter` (m); `mass_flux` in kg/(m^2 s) is finite and at least 0. Names in order: `p1`, `mass_flux`, `temperature`, `gas_constant`, `friction_factor`, `length`, `diameter`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** An input is invalid (`Error::InvalidInput`) or the flux is above the top flux (`Error::NoValue`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** Bisection on the pressure with the isothermal flux equation.

### `isothermal_inlet_pressure`

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

- **Call:**
  ```c
  int32_t rm_comp_isothermal_inlet_pressure(double p2, double mass_flux, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_isothermal_inlet_pressure_f32(float p2, float mass_flux, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Inlet pressure in Pa. A flag is 1.0 or 0.0.
- **Inputs:** Positive finite `p2` (Pa), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m), `diameter` (m); `mass_flux` in kg/(m^2 s) is finite and at least 0. Names in order: `p2`, `mass_flux`, `temperature`, `gas_constant`, `friction_factor`, `length`, `diameter`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** An input is invalid (`Error::InvalidInput`) or no inlet pressure exists (`Error::NoValue`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** Closed bracket and bisection on the isothermal flux equation.

### `adiabatic_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

- **Call:**
  ```c
  int32_t rm_comp_adiabatic_mass_flux(double gamma, double p1, double t1, double p2, double gas_constant, double loss, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_adiabatic_mass_flux_f32(float gamma, float p1, float t1, float p2, float gas_constant, float loss, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Mass flux in kg/(m^2 s), Mach 1, Mach 2, outlet temperature in K, outlet pressure in Pa and the choked flag. A flag is 1.0 or 0.0.
- **Inputs:** Finite `gamma > 1`; positive finite `p1` (Pa), `t1` (K), `p2` (Pa, not above `p1`) and `gas_constant` (J/(kg K)); finite `loss > 0`. Names in order: `gamma`, `p1`, `t1`, `p2`, `gas_constant`, `loss`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** An input is invalid (`Error::InvalidInput`) or no result exists (`Error::NoValue`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** Bisection on the inlet Mach number with the Fanno friction parameter and pressure ratio.

### `volumetric_flow_at_reference`

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

- **Call:**
  ```c
  int32_t rm_comp_volumetric_flow_at_reference(double mass_flow, double gas_constant, double reference_pressure, double reference_temperature, double *out, rm_comp_error_detail *detail);
  int32_t rm_comp_volumetric_flow_at_reference_f32(float mass_flow, float gas_constant, float reference_pressure, float reference_temperature, float *out, rm_comp_error_detail *detail);
  ```
  Header: `ricemath_fluid_compressible_pipe_flow.h`. The caller gives `out` room for 6 values. Results: Volume flow in m^3/s. A flag is 1.0 or 0.0.
- **Inputs:** Finite `mass_flow >= 0` (kg/s); positive finite `gas_constant` (J/(kg K)), `reference_pressure` (Pa) and `reference_temperature` (K). Names in order: `mass_flow`, `gas_constant`, `reference_pressure`, `reference_temperature`.
- **Result:** `int32_t` status. On status 0, `out` holds the values in the order above. On any other status `out` does not change.
- **Errors:** An input is invalid (`Error::InvalidInput`). The status is `RM_COMP_INVALID_INPUT` or `RM_COMP_NO_VALUE`; `RM_COMP_NULL_POINTER` when `out` is null. Correct the input that `detail->field` names.
- **Method:** Q = m R T_ref / p_ref.

### Example for the pipe-flow functions

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluid_compressible_pipe_flow.h"

int main(void)
{
    double out[6] = {0.0};
    /* Air at 300 K, 5 bar to 4.5 bar in 100 m of 50 mm pipe, Darcy f = 0.02, isothermal. */
    int32_t status = rm_comp_isothermal_mass_flux(500000.0, 450000.0, 300.0, 287.05, 0.02, 100.0, 0.05, out, NULL);
    printf("%d %.10g %.10g %g\n", (int)status, out[0], out[1], out[2]);
    /* Adiabatic, loss number 40, 3 bar to 2.5 bar. */
    status = rm_comp_adiabatic_mass_flux(1.4, 300000.0, 300.0, 250000.0, 287.05, 40.0, out, NULL);
    printf("%d %.10g %.10g %.10g %.10g %.10g %g\n", (int)status, out[0], out[1], out[2], out[3], out[4], out[5]);
    /* An invalid inlet pressure: status 1 (invalid input) plus 256 for the argument position. */
    status = rm_comp_isothermal_mass_flux(0.0, 450000.0, 300.0, 287.05, 0.02, 100.0, 0.05, out, NULL);
    printf("%d %d\n", (int)(status & 255), (int)(status >> 8));
    return 0;
}
```
```text
0 117.1214584 450000 0
0 88.95631741 0.07354123625 0.08822854586 299.8576638 250000 0
1 1
```

## Errors

Every function that computes returns 0 on success. On failure it returns a code: `kind + 256 * (position + 1)`. Here `position` is the zero-based position of the argument among all C arguments (the output pointer counts). If no argument applies, the position part is zero and the code equals the kind.

| Kind | Value | `rm_comp_status_name` | Meaning |
|---|---:|---|---|
| `RM_COMP_OK` | 0 | `ok` | Success |
| `RM_COMP_INVALID_INPUT` | 1 | `invalid_input` | An input is outside its domain |
| `RM_COMP_NO_VALUE` | 2 | `no_value` | No finite value exists for the inputs |
| `RM_COMP_NO_CONVERGENCE` | 3 | `no_convergence` | The solver did not converge |
| `RM_COMP_NULL_POINTER` | 4 | `null_pointer` | The output pointer is null |
| `RM_COMP_PANIC` | 5 | `panic` | The core call panicked |
| `RM_COMP_UNKNOWN_ERROR` | 6 | `unknown_error` | An unrecognized core error variant |


Only status 0 writes `*out`. Every other status leaves it unchanged. Checks run in this order: null `out`, then the `regime` or `branch` code if present, then the other inputs in argument order (`gamma` first where present). A valid input with an unattainable result gives `RM_COMP_NO_VALUE`.

Read a code with these functions. None of them has a `detail` argument:

- `int32_t rm_comp_error_kind(int32_t code)` gives `code & 255`.
- `const char *rm_comp_error_kind_name(int32_t code)` gives the kind name as a static string.
- `const char *rm_comp_status_name(int32_t status)` takes a kind alone and gives the same names. An unknown kind gives `unknown`.
- `const char *rm_comp_version(void)` gives the version of the core crate.
- The position is `(code >> 8) - 1`. The value -1 means no argument. For example, code 513 means kind 1 (`invalid_input`) at position 1.

The C library stores no error state. You can decode a code on any thread, after any number of later calls. Calls from several threads with separate output storage need no lock.

Positions of the arguments:

| Function group | Positions |
|---|---|
| Most functions | `gamma` 0, `mach` / `ratio` / `value` / `nu` / `mach2` 1, `out` 2 |
| `oblique_shock_deflection`, `oblique_shock_downstream_mach` | `gamma` 0, `mach` 1, `beta` 2, `out` 3 |
| `expansion_fan_mach` | `gamma` 0, `mach` 1, `turn` 2, `out` 3 |
| Five functions with `regime` (listed above) | `gamma` 0, `ratio` / `value` 1, `regime` 2, `out` 3 |
| `oblique_shock_wave_angle` | `gamma` 0, `mach` 1, `theta` 2, `branch` 3, `out` 4 |
| `mach_angle` | `mach` 0, `out` 1 |
| `prandtl_meyer_max_angle` | `gamma` 0, `out` 1 |


### Error detail

Pass a pointer to an `rm_comp_error_detail` as the last argument to learn the reason in words. The struct has size 208 bytes:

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


`set` marks the valid number fields with `RM_COMP_DETAIL_EXPECTED` (1), `RM_COMP_DETAIL_FOUND` (2), `RM_COMP_DETAIL_INDEX` (4), `RM_COMP_DETAIL_EXPECTED_VALUE` (8) and `RM_COMP_DETAIL_FOUND_VALUE` (16). No error of this library has a number, so `set` and all number fields are 0. `code` equals the return code. `field` names the argument that failed. A null `out` gives field `out` and reason `the pointer is null`. A caught panic gives an empty field and reason `the library had an internal error`. The text arrays hold NUL-terminated UTF-8.

Every call writes a non-null `detail`. On success every byte is zero. On success the output is written before the detail struct. On failure the output does not change.

## Number types

The number forms need `#include "ricemath_fluid_compressible_number_forms.h"`. It includes the main header and declares `rm_ratio`.

- `double` is the f64 type. `float` is the f32 type. Use the `_f32` function when every input is a `float`.
- An f32 function computes in single precision. Its result is the same, bit for bit, as the result of the Rust function for `f32` with the same inputs. It is not an f64 result rounded to `float`.
- `_ratio`: each real input is an `rm_ratio { int64_t num; int64_t den; }`. The library rounds each ratio one time to `double`. A denominator of 0 gives `RM_COMP_INVALID_INPUT` with the name of the input.
- `_i64`: each real input is an `int64_t`. This form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53 (9007199254740992). `_i64` gives `RM_COMP_INVALID_INPUT` for an integer that `double` cannot hold, for example 2^53 + 1. An `int32_t` goes into `_i64` with no loss.
- A function with an exact result (`rm_comp_compression_power`, `rm_comp_compression_power_mass`, `rm_comp_volumetric_flow_at_reference`) gives an `rm_ratio` from `_ratio` and from `_i64`. A result that does not fit in an `rm_ratio` gives `RM_COMP_NO_VALUE`. Each other function gives the `double` (or the `int32_t`) of its plain form.
- `int32_t` holds the status codes, `regime` and `branch`. `uint32_t` and `uint64_t` are used only in `rm_comp_error_detail`.
- Print an f64 result with `%.17g` to see every bit. Print an f32 result with `%.9g`, after a cast to `double`.
- Inputs must be finite. A NaN or an infinity gives `RM_COMP_INVALID_INPUT`.

The example is `capi/examples/number_forms.c`. Its output:

```text
f32: status 0, 1.79999995
ratio: status 0, 1.7999999999999998
i64: status 0, 3
exact: status 0, 14/5
2^53 + 1: status 257
denominator 0: status 257
```

Functions with no `_ratio` and no `_i64` form:

- `rm_comp_batch_kernel`: it has no real number.
- `rm_comp_pipeline_flow`, `rm_comp_pipeline_flow_all`, `rm_comp_pipeline_inlet_pressure`, `rm_comp_pipeline_outlet_pressure`, `rm_comp_pipeline_length` and `rm_comp_pipeline_diameter`: each takes a struct of inputs, and the library does not allocate one for a caller.
- `rm_comp_isentropic_mach_from_area_ratio`, `rm_comp_oblique_shock_wave_angle` and `rm_comp_conical_shock_wave_angle_taylor_maccoll`: the list of number forms (`docs/number-forms.tsv`) has `-` for them, because the Rust forms with an enum argument are not written yet. The names are `isentropic_mach_from_area_ratio`, `oblique_shock_wave_angle` and `conical_shock_wave_angle_taylor_maccoll`.

## Accuracy

The C library has no formula of its own. It calls the Rust crate, so each result is the Rust result for the same type and values. The Rust results were compared with reference values:

- The comparison covers all 50 functions. It has 6,653 f64 cases and 6,609 f32 cases. Of these, 1,159 f64 cases and 1,212 f32 cases expect an error.
- The reference values come from mpmath at 70 digits. A second check with sympy covers the oblique wave angle. Another check with numpy and scipy in double precision covers most cases.
- The Rust tests also check identities, limits, rising and falling order, and round trips of the inverse functions.
- The largest error is 127.90 for f64 and 51.93 for f32. The unit is the rounding step of the type, scaled for each case. So the largest error is about one rounding step. This is not a guarantee of relative error.
- The values were not compared with the printed NACA Report 1135 tables or with another gas-dynamics package.
- A test checks that the C functions give the same bits as the Rust functions for all these cases.

The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Numbers with an uncertainty

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. The plain calls above do not change. A program that uses only the plain header needs no new type and no new library. To use the measured calls, add `#include "ricemath_fluid_compressible_uncertain_calls.h"`. It includes `ricemath_fluid_compressible_uncertain.h`, which defines the types `rm_measured` (`value`, `std_dev`) and `rm_measured_out` (`value`, `std_dev`, `note`), the `float` types `rm_measured_f32` and `rm_measured_out_f32`, and the extra codes. The release archive holds all three headers in `include`, and they link with the same library. Each plain function `F` has four more entry points: `F_u` and `F_f32_u` for independent measured inputs, and `F_propagate` and `F_f32_propagate` for linked inputs.

### Plain and measured calls side by side

The measured call takes the same inputs in the same order. Each real input becomes an `rm_measured`. A `regime` or `branch` code stays a plain `int32_t` at its plain position. The output is an `rm_measured_out *`, then the error detail, which is last in both forms.

```c
/* plain */
int32_t rm_comp_isentropic_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
/* measured */
int32_t rm_comp_isentropic_pressure_ratio_u(rm_measured gamma, rm_measured mach, rm_measured_out *out, rm_comp_error_detail *detail);
```

### Read the note after status 0

Status 0 does not mean that nothing needs attention. Always read `out->note` after a status of 0.

- `note` 0: nothing to report.
- `note` kind 1 is `RM_NOTE_NEAR_LIMIT`: an input, or a corner of the calculation, is within two standard deviations of its limit. The value and `std_dev` are still valid numbers. Treat the note as a warning.
- `note` kind 2 is `RM_NOTE_UNAVAILABLE`: the output has no correct standard deviation, and `value` and `std_dev` are NaN. Do not use them.
- The kind is `note & 255`. The input position is `(note >> 8) - 1`, counted from 0 in the order of the call. A note of kind alone, with no position, is not tied to one input. `rm_fluid_compressible_note_text(note)` gives static text. Do not free it.

Every call of this library has one output. When that output has no correct standard deviation, the call fails with `RM_COMP_UNAVAILABLE` (9) and does not write the output. The other errors are the plain ones, plus `RM_COMP_BAD_STD_DEV` (7, a standard deviation that is negative, infinite or NaN, with the field `std_dev`) and `RM_COMP_BAD_CORRELATION` (8). A nominal value outside the range of the function is an error too. After any failed call every output buffer is unchanged. `rm_fluid_compressible_u_status_name(status)` gives the name of a status.

The program below shows a valid call, a call with a near-limit warning, a bad `std_dev`, and a linked-input call. The second call has `gamma` 1.015 with a deviation of 0.01, so two deviations reach below the limit 1.

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_fluid_compressible_uncertain_calls.h"

static void show(const char *label, int32_t status, const rm_measured_out *out, const rm_comp_error_detail *detail)
{
    if (status != RM_COMP_OK) {
        printf("%s: error %s (%s: %s)\n", label, rm_fluid_compressible_u_status_name(status),
               detail->field, detail->reason);
        return;
    }
    /* Status 0 is not the end: read note as well. */
    if (out->note == 0) {
        printf("%s: %.6g +- %.3g\n", label, out->value, out->std_dev);
    } else if ((out->note & 255) == RM_NOTE_NEAR_LIMIT) {
        printf("%s: %.6g +- %.3g, warning on input %d: %s\n", label, out->value, out->std_dev,
               (int)(out->note >> 8) - 1, rm_fluid_compressible_note_text(out->note));
    } else {
        printf("%s: unavailable: %s\n", label, rm_fluid_compressible_note_text(out->note));
    }
}

int main(void)
{
    rm_measured_out out = {0.0, 0.0, 0};
    rm_comp_error_detail detail;
    rm_measured gamma = {1.4, 0.01};
    rm_measured mach = {2.0, 0.05};
    rm_measured low_gamma = {1.015, 0.01};
    rm_measured bad = {1.4, -1.0};
    double values[2] = {1.4, 2.0}, std_devs[2] = {0.01, 0.05}, grad[2];
    int32_t status;

    status = rm_comp_isentropic_pressure_ratio_u(gamma, mach, &out, &detail);
    show("valid", status, &out, &detail);
    status = rm_comp_isentropic_pressure_ratio_u(low_gamma, mach, &out, &detail);
    show("near limit", status, &out, &detail);
    status = rm_comp_isentropic_pressure_ratio_u(bad, mach, &out, &detail);
    show("bad std_dev", status, &out, &detail);
    status = rm_comp_isentropic_pressure_ratio_propagate(values, std_devs, NULL, &out, grad, &detail);
    show("propagate", status, &out, &detail);
    printf("gradient: %.6g %.6g\n", grad[0], grad[1]);
    return 0;
}
```
```text
valid: 7.82445 +- 0.609
near limit: 7.39013 +- 0.728, warning on input 0: near_limit: an input is within 2 standard deviations of a limit
bad std_dev: error bad_std_dev (std_dev: std_dev is negative, infinite or NaN)
propagate: 7.82445 +- 0.609
gradient: 1.684 12.1714
```

### Linked inputs: the propagate form

Use `F_propagate` (`double`) or `F_f32_propagate` (`float`) when the inputs are not independent, or when you want the derivatives. Its arguments are, in this order:

- `values` and `std_devs`: arrays of the real inputs, in the order of the plain call. A `regime` or `branch` code is not in these arrays.
- `correlation`: a row-major N by N matrix, where N is the number of real inputs, or `NULL`. `NULL` means that the inputs are independent (the identity matrix).
- the `regime` or `branch` code, if the plain call has one, directly after `correlation`.
- `out`, an `rm_measured_out *`.
- `out_grad`: N numbers, the derivative of the output with respect to each input in the same order, or `NULL`. An input with `std_dev` 0 (an exact input) still has its derivative in `out_grad`.
- `detail`, last, as in every call.

The variance is the full sum of `g[i] g[j] u[i] u[j] r[i][j]`, with the gradient `g`, the deviations `u` and the correlation `r`. A bad correlation matrix gives `RM_COMP_BAD_CORRELATION`. In the error code of a propagate call, the position part is the index of the input in the arrays plus one. A null pointer has position 0, and `detail.field` names it (`values`, `std_devs` or `out`). `detail` is the trailing argument and holds the field and the reason of the error. On success it is all zero.

## Release notes

Newest first. Only what a user of the C library can see.

### Unreleased

- The C library provides static and shared libraries and the header `capi/include/ricemath_fluid_compressible.h`. Every function is available in `f64` and `f32`. Build from this repository as the [Install](#install) section shows.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).


### Measured forms reserved for a separate C task

| Rust form | C interface reason |
|---|---|
| `isentropic_t_rise_compression_u` | not exported, the C form comes with its own task |
| `polytropic_exponent_u` | not exported, the C form comes with its own task |
| `polytropic_efficiency_from_exponent_u` | not exported, the C form comes with its own task |
| `isentropic_efficiency_from_polytropic_u` | not exported, the C form comes with its own task |
| `polytropic_efficiency_from_isentropic_u` | not exported, the C form comes with its own task |
| `compression_power_u` | not exported, the C form comes with its own task |
| `compression_power_mass_u` | not exported, the C form comes with its own task |
| `mass_flow_parameter_u` | not exported, the C form comes with its own task |
| `choked_flow_parameter_u` | not exported, the C form comes with its own task |
| `mass_flow_u` | not exported, the C form comes with its own task |
| `throat_area_for_mass_flow_u` | not exported, the C form comes with its own task |
| `critical_pressure_ratio_u` | not exported, the C form comes with its own task |
| `nozzle_pressure_ratios_u` | not exported, the C form comes with its own task |
| `nozzle_shock_location_u` | not exported, the C form comes with its own task |
| `thrust_coefficient_u` | not exported, the C form comes with its own task |
| `characteristic_velocity_u` | not exported, the C form comes with its own task |
| `specific_impulse_u` | not exported, the C form comes with its own task |
| `isothermal_choke_pressure_ratio_u` | not exported, the C form comes with its own task |
| `isothermal_outlet_pressure_u` | not exported, the C form comes with its own task |
| `isothermal_inlet_pressure_u` | not exported, the C form comes with its own task |
| `volumetric_flow_at_reference_u` | not exported, the C form comes with its own task |
| `isothermal_mass_flux_u` | not exported, the C form comes with its own task |
| `adiabatic_mass_flux_u` | not exported, the C form comes with its own task |
| `pipeline_inlet_pressure_u` | not exported, the C form comes with its own task |
| `pipeline_outlet_pressure_u` | not exported, the C form comes with its own task |
| `pipeline_length_u` | not exported, the C form comes with its own task |
| `pipeline_diameter_u` | not exported, the C form comes with its own task |

## Technical notes

For maintainers.

- `capi/` is a thin C layer over the Rust crate. It has no formula of its own. All 50 functions have f64 and f32 entry points, 100 in all.
- Core panics that unwind are caught at the C boundary and return `RM_COMP_PANIC` without writing the output. A panic set to abort cannot be caught.
- `unsafe` is used only at the C boundary, each time with a `// SAFETY:` comment. The core Rust crate has no unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- The core error name is matched exactly against the C argument names, with no aliases. An unmatched name gives no position. No-value and no-convergence errors have no argument name.
- The gate builds the library, compiles `capi/tests/smoke.c` as C99 with `-Wall -Wextra -Werror -pedantic`, compiles the header as C++11, and compiles `capi/examples/example.c` against the static and the shared library. It compares each output with the block of the larger example above.
- The gate creates `target/capi`, compiles the example against both static and shared libraries, and compares each output with the block below.
- The gate compiles and runs each block of the page programs and compares the output.
- `capi/tests/c_page_examples.rs` compiles every block that follows a `<!-- c-example -->` line, runs it and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
