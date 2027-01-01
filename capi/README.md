# C library: number forms

Headers: `capi/include/`. The full page is `docs/c-api.md`.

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
