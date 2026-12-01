# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate. It has no import and it is not published.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate `wasm/` with call exports for all 50 functions | done |
| 2 | JavaScript wrapper `wasm/js/` with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

| Export | Meaning |
| --- | --- |
| `rm_comp_wasm_call(function, branch, count, a0, a1, a2) -> i32` | Calls function number `function` in f64 on the first `count` arguments; returns the status |
| `rm_comp_wasm_call_f32(...)` | The same, computed in f32 |
| `rm_comp_wasm_result() -> f64` | Value of the last call (NaN after a failure) |
| `rm_comp_wasm_error_ptr() -> u32` | Address of the error record of the last call |
| `rm_comp_wasm_function_count() -> u32` | 50 |
| `rm_comp_wasm_function_name(function) -> u32` | Address of the NUL-terminated name; 0 above 49 |
| `rm_comp_wasm_function_arity(function) -> u32` | Argument count; 0 above 49 |
| `rm_comp_wasm_function_branch(function) -> u32` | Branch kind; 0 above 49 |
| `rm_comp_wasm_status_name(status) -> u32` | Address of the status name |
| `rm_comp_wasm_version() -> u32` | Address of the version text |

Call order: call `rm_comp_wasm_call` (or `_f32`), read the status, then read `rm_comp_wasm_result()` and, on
a failure, the record at `rm_comp_wasm_error_ptr()`. One instance is for one thread. A Rust panic is a trap
(`WebAssembly.RuntimeError`).

Error record: size 128; `status` (i32) at 0, `name` (28 bytes, NUL-terminated) at 4, `reason` (96 bytes,
NUL-terminated) at 32.

Status codes: 0 ok, 1 invalid_input, 2 no_value, 3 no_convergence, 4 null_pointer, 5 panic, 6 unknown_error,
100 bad_call (unknown number, wrong argument count, branch code not 0 or 1 for a function with a branch).

The arguments are `gamma` (not for `mach_angle`), then the other numbers. Branch kind: none, regime
(0 subsonic, 1 supersonic) or shock branch (0 weak, 1 strong).

| Number | Function | Arguments | Branch |
| --- | --- | --- | --- |
| 0 | `expansion_fan_mach` | gamma, a1, a2 | none |
| 1 | `fanno_density_ratio` | gamma, a1 | none |
| 2 | `fanno_friction_parameter` | gamma, a1 | none |
| 3 | `fanno_mach_from_friction_parameter` | gamma, a1 | regime |
| 4 | `fanno_mach_from_pressure_ratio` | gamma, a1 | none |
| 5 | `fanno_mach_from_temperature_ratio` | gamma, a1 | none |
| 6 | `fanno_mach_from_total_pressure_ratio` | gamma, a1 | regime |
| 7 | `fanno_pressure_ratio` | gamma, a1 | none |
| 8 | `fanno_temperature_ratio` | gamma, a1 | none |
| 9 | `fanno_total_pressure_ratio` | gamma, a1 | none |
| 10 | `fanno_velocity_ratio` | gamma, a1 | none |
| 11 | `isentropic_area_ratio` | gamma, a1 | none |
| 12 | `isentropic_density_ratio` | gamma, a1 | none |
| 13 | `isentropic_mach_from_area_ratio` | gamma, a1 | regime |
| 14 | `isentropic_mach_from_density_ratio` | gamma, a1 | none |
| 15 | `isentropic_mach_from_pressure_ratio` | gamma, a1 | none |
| 16 | `isentropic_mach_from_temperature_ratio` | gamma, a1 | none |
| 17 | `isentropic_pressure_ratio` | gamma, a1 | none |
| 18 | `isentropic_temperature_ratio` | gamma, a1 | none |
| 19 | `mach_angle` | a1 | none |
| 20 | `normal_shock_density_ratio` | gamma, a1 | none |
| 21 | `normal_shock_mach` | gamma, a1 | none |
| 22 | `normal_shock_mach_from_density_ratio` | gamma, a1 | none |
| 23 | `normal_shock_mach_from_downstream_mach` | gamma, a1 | none |
| 24 | `normal_shock_mach_from_pressure_ratio` | gamma, a1 | none |
| 25 | `normal_shock_mach_from_temperature_ratio` | gamma, a1 | none |
| 26 | `normal_shock_mach_from_total_pressure_ratio` | gamma, a1 | none |
| 27 | `normal_shock_pitot_ratio` | gamma, a1 | none |
| 28 | `normal_shock_pressure_ratio` | gamma, a1 | none |
| 29 | `normal_shock_temperature_ratio` | gamma, a1 | none |
| 30 | `normal_shock_total_pressure_ratio` | gamma, a1 | none |
| 31 | `oblique_shock_deflection` | gamma, a1, a2 | none |
| 32 | `oblique_shock_downstream_mach` | gamma, a1, a2 | none |
| 33 | `oblique_shock_max_deflection` | gamma, a1 | none |
| 34 | `oblique_shock_max_deflection_wave_angle` | gamma, a1 | none |
| 35 | `oblique_shock_sonic_deflection` | gamma, a1 | none |
| 36 | `oblique_shock_sonic_wave_angle` | gamma, a1 | none |
| 37 | `oblique_shock_wave_angle` | gamma, a1, a2 | shock branch |
| 38 | `prandtl_meyer_angle` | gamma, a1 | none |
| 39 | `prandtl_meyer_mach` | gamma, a1 | none |
| 40 | `prandtl_meyer_max_angle` | gamma | none |
| 41 | `rayleigh_density_ratio` | gamma, a1 | none |
| 42 | `rayleigh_mach_from_pressure_ratio` | gamma, a1 | none |
| 43 | `rayleigh_mach_from_total_pressure_ratio` | gamma, a1 | regime |
| 44 | `rayleigh_mach_from_total_temperature_ratio` | gamma, a1 | regime |
| 45 | `rayleigh_pressure_ratio` | gamma, a1 | none |
| 46 | `rayleigh_temperature_ratio` | gamma, a1 | none |
| 47 | `rayleigh_total_pressure_ratio` | gamma, a1 | none |
| 48 | `rayleigh_total_temperature_ratio` | gamma, a1 | none |
| 49 | `rayleigh_velocity_ratio` | gamma, a1 | none |
