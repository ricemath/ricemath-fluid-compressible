# PLAN: ricemath-fluid-compressible

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner to
publish; nothing is on crates.io yet and `publish = false` remains set. The owner does the first publish.
The row keys below are written by their tails (the service adds the project prefix `COMPRESSIBLE-`).
Plan source: the owner's `ricemathplan` directory (domains/fluid-fluids-aero.md row FLUID-3;
08-owner-decisions.md; 14-citations-and-validation.md).

## Scope of release 0.1

One-dimensional compressible flow of a perfect gas with a constant ratio of specific heats `gamma`, for
`f32` and `f64`:

- Isentropic flow: `T0/T`, `p0/p`, `rho0/rho`, `A/A*` from the Mach number (seed); the Mach number from
  each of them (the area ratio on the subsonic or the supersonic branch: the caller chooses).
- Normal shock: the downstream Mach number, `p2/p1`, `rho2/rho1`, `T2/T1`, `p02/p01`, `p02/p1`; the upstream
  Mach number from each ratio where the ratio is monotonic, and from the downstream Mach number.
- Oblique shock: the deflection from the wave angle and the Mach number (theta-beta-M), the downstream
  Mach number, the wave angle from the deflection on the weak and the strong branch, the maximum deflection
  and its wave angle, the sonic point (wave angle and deflection).
- Prandtl-Meyer: the function `nu(M)`, its maximum, its inverse, the Mach number after an expansion fan,
  the Mach angle.
- Fanno flow: `T/T*`, `p/p*`, `rho/rho*`, `V/V*`, `p0/p0*`, `4 f L* / D`; the Mach number from
  `4 f L* / D` and `p0/p0*` (both branches), from `T/T*` and `p/p*`.
- Rayleigh flow: `p/p*`, `T/T*`, `rho/rho*`, `V/V*`, `T0/T0*`, `p0/p0*`; the Mach number from `T0/T0*` and
  `p0/p0*` (both branches) and from `p/p*`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope and to the plan row (2026-11-30):

1. Compressible pipe flow (isothermal and adiabatic flow with a friction factor input) is named by the plan
   row FLUID-3 but is not in 0.1: it is a later release (it needs the friction factor of
   `ricemath-fluid-friction` as an input and its own validation).
2. The seed holds the isentropic forward relations complete (four functions). The isentropic inverse
   solves are a row of their own, as the other inverse functions.
3. Inverse functions whose forward function is not monotonic over all Mach numbers take a branch
   (`Regime::Subsonic` or `Regime::Supersonic`). `T/T*` of Rayleigh flow has its maximum at
   `M = 1 / sqrt(gamma)`, not at Mach 1: it has no inverse in 0.1.
4. The oblique shock is two rows: the closed forms (`oblique`) and the wave angle from the deflection
   (`oblique_wave`, a solver), so that each row keeps the line limit.
5. No independent gas-dynamics package is a validation route: the Python package `fluids` is not installed
   where the fixtures were made, and NACA Report 1135 was not read (it is not on that machine). Route S of
   the generator (an independent mpmath calculation of each relation) takes that place. A later row may add
   a comparison with the printed tables of NACA Report 1135 when a session reads them.

Later, not in 0.1: compressible pipe flow (isothermal, adiabatic) with a friction factor input; conical
shocks (the Taylor-Maccoll equation); real gas and variable `gamma`; shock polars and reflected shocks;
unit types; the Python package (its own repository); calculator pages; other languages; a
comparison with NACA Report 1135 tables; the platform matrix of the owner decision of 2026-11-28 (a row of
its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `FRAC_PI_2`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and operations the functions need (`abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `tan`, `asin`, `atan`, `atan2`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Units: every ratio has no unit; angles are in radians; `4 f L* / D` uses the Fanning friction factor `f` (the Darcy factor is `4 f`). A star is the sonic state of the same Fanno or Rayleigh flow; index 0 is the stagnation state; for a shock, index 1 is upstream and index 2 downstream. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Input rules, checked first, in the order of the arguments, `gamma` first: `gamma` finite and greater than 1; `mach` finite and at least 0, greater than 0 where the value is infinite at Mach 0 (`A/A*`, `p/p*`, `rho/rho*`, `p0/p0*`, `4 f L* / D` of Fanno flow, `rho/rho*` of Rayleigh flow), at least 1 for a shock and for Prandtl-Meyer flow; `beta` finite, greater than 0 and at most `FRAC_PI_2` of the type; `theta`, `ratio`, `value`, `nu`, `turn`, `mach2` finite and at least 0. `NoValue`: the inputs are valid but no value exists (a wave angle below the Mach angle, a deflection above the maximum, a ratio that no Mach number of the branch gives, a result above the largest value of the type). `NoConvergence`: the step limit of the solver. Helpers: `crate::error::{check_gamma, check_non_negative, check_positive, check_at_least_one, check_wave_angle, value}`. |
| C4 | The functions are free functions with `gamma` as the first argument (no gas type): `isentropic_area_ratio(gamma, mach)`. Every function name is unique in the crate (it starts with its flow: `isentropic_`, `normal_shock_`, `oblique_shock_`, `prandtl_meyer_`, `fanno_`, `rayleigh_`), so the crate root can re-export all of them. |
| C5 | Branches: `Regime { Subsonic, Supersonic }` and `ShockBranch { Weak, Strong }` (`src/regime.rs`). The caller chooses; a function never guesses. At the value of Mach 1 (or at the maximum deflection) both branches give the same answer. |
| C6 | The private solver `crate::solve::solve_monotone(f, lo, hi, grow, target)` (rule in its module doc): a bracket that can grow up (`hi` doubles) or down (`lo` halves), then at most 200 Illinois or bisection steps, stop at `hi - lo <= 2 EPSILON max(|lo|, |hi|)`. No allocation, no other crate. Every inverse function without a closed form uses it with the bracket that its stub doc names. |
| C7 | Stable forms. Each stub doc states the method to write, step by step. Where the textbook form cancels, the method does not: powers with a large exponent `1 / (gamma - 1)` as `exp(e * ln_1p(d))` (gamma near 1); `M^2 - 1` as `(M - 1)(M + 1)`; `1 / M^2` forms where `M * M` overflows; the Prandtl-Meyer function by its series near Mach 1; `4 f L* / D` with `ln(1 + u) - u` by its series near Mach 1; `exp(x + ln(p))` where `exp(x)` overflows. The isentropic seed functions show the pattern. |
| C8 | Oblique shock: the deflection by `atan2` of the two sides of the theta-beta-M relation; the downstream Mach number with `beta - theta` by `atan2` (no cancellation for gamma near 1); the maximum deflection and the sonic point from closed forms of `sin^2(beta)` with `cos^2(beta)` computed without cancellation near Mach 1 (the rationalized form in the stub doc); the wave angle from the deflection by the solver of C6 between the Mach angle, the wave angle of the maximum and `pi / 2`. |
| C9 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o|`; for a function computed as `exp(sum of terms)`, `|o| max(1, sum of |terms|)` (the rounding of the exponent); for the oblique deflection and downstream Mach number `|o| + sum of |a do/da|` over the arguments (a relative rounding of an argument); for an inverse function `|o| + min(|v / v'|, sqrt(2 |v| / (eps |v''|)))` (the condition of a root, also at a double root where the branches meet). `k` of a forward function is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function and `gamma`: in the seed 3094 of 3168 forward value rows of the f64 file have `k = 16`; the largest is 128 (`oblique_shock_deflection` at `gamma = 1 + 2^-20`), then 32 (`fanno_friction_parameter` at `gamma = 5/3`); in the f32 file 2997 of 3089 rows have `k = 16` and the largest is 64. `k = 256` for every inverse row (not measured: no float mirror of the solver). Measured in the seed with the crate code (units of `eps scale`): `isentropic_temperature_ratio` 1.0 (f64) and 0.76 (f32), `isentropic_pressure_ratio` 1.21 and 1.29, `isentropic_density_ratio` 0.88 and 0.78, `isentropic_area_ratio` 0.85 and 0.89. The textbook forms fail the bounds in the hard cases (checked in the seed session with numpy: `p0/p` and `rho0/rho` at `gamma = 1 + 2^-20` up to 3e4 bounds, `nu(M)` near Mach 1 1e5, `4 f L* / D` near Mach 1 6e10, the maximum deflection near Mach 1 with `asin`, `p0/p0*` of Rayleigh flow 3e4); `tests/replay_guard.rs` holds one such test for the seed. |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 50 functions, columns `function gamma branch a1 a2 error o o_dec scale k x mono`. Grids: `gamma` in 1.4, 1.3, 1.1, 5/3, 1.001, `1 + 2^-20`; Mach 0, 1e-8, 1e-3, 0.1, 0.5, 0.9, `1 - 2^-20`, 1, `1 + 2^-20`, 1.001, 1.5, 2, 3, 5, 10, 100, 1e4, 1e8, 1e20; oblique shock Mach 1, `1 + 2^-20`, 1.05 to 1e4 with 7 wave angles between the Mach angle and `pi / 2` and 8 deflections from 0 to `1.001` times the maximum; inverse rows at the forward values of the Mach grid (to Mach 100 where the value has a finite limit as Mach goes to infinity, else to 1e8) plus values outside the range; input error rows for every argument. A value above the largest value of the type is a `NoValue` row; a value below the smallest normal value is not written (9 rows in f64, 36 in f32). |
| C11 | One public module per row (`isentropic_inverse`, `normal_shock`, `normal_shock_inverse`, `oblique`, `oblique_wave`, `prandtl_meyer`, `fanno`, `fanno_inverse`, `rayleigh`, `rayleigh_inverse`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from the
gas-dynamics equations (energy, mass and momentum of a perfect gas). Each spec cites NACA Report 1135 (the
source that the plan names) with `read: none` and no locator. No code of another gas-dynamics library was
read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The closed form of each relation in mpmath at 70 digits; for an inverse function the root of the route O forward function by a bracketing solver in mpmath | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the energy equation, `mpmath.quad` of `cp dT / T`, the mass flux (isentropic); the mass, momentum and energy equations of the shock with the velocity ratio as the second root of their quadratic (normal shock, and on the normal component for the oblique shock); a root of `d theta / d beta` and of `M2 - 1` (maximum deflection, sonic point); the cubic in `sin^2(beta)` solved with sympy `nroots` (wave angle); `mpmath.quad` of the defining integrals (Prandtl-Meyer, `4 f L* / D`); the conservation equations (Fanno, Rayleigh); Newton steps from another start and the residual (inverse functions). The generator stops when O and S differ by more than 1e-45 relative (largest difference: 2.3e-52) | the generator only |
| X | numpy float64 of the textbook form (forward), `scipy.optimize.brentq` in float64 on it (inverse): a coarse check (an `x` farther than 1e-6 scale from `o` is dropped: 104 of 6653 rows in f64) | the `x` column |
| P | Properties: the values at Mach 0 and 1 (every ratio 1 at the sonic state, no shock at Mach 1, `nu(1) = 0`, `4 f L* / D = 0` at Mach 1); the gas law between the ratios; round trips of the inverse functions; the branches meet at Mach 1 and at the maximum deflection; the `mono` column (a function rises or falls with the Mach number where the oracle does) | `tests/common/`, the test files |

There is no independent gas-dynamics package route in this seed.

Hard cases in the fixtures: Mach `1 - 2^-20`, `1 + 2^-20` and 1.001 (cancellation near the sonic point);
Mach 1e8 and 1e20 (overflow of `M * M` in f32, results above the largest value of the type); `gamma = 1 + 2^-20`
and 1.001 (powers with an exponent near `1 / (gamma - 1)`) and `gamma = 5/3`; the two `A/A*` branches near
Mach 1 (a double root); the oblique shock at `1 - 2^-16` times the maximum deflection on both branches; the f32
file with its own rounded inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method (forward functions) or from the condition of the
problem (inverse functions), not from the code of the row. If a row cannot meet a tolerance with a correct
method, the author does not change the fixture and writes in the commit message: the function, the fixture
rows (gamma, branch, arguments), the largest measured error in units of the fixture bound, and the method
used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, solver, `isentropic`, oracle, fixtures, stubs, specs, gate | - |
| ISENTROPIC-INVERSE-SOLVES | `isentropic_inverse`: 4 functions | - |
| NORMAL-SHOCK-RELATIONS | `normal_shock`: 6 functions | - |
| OBLIQUE-SHOCK-ANGLES | `oblique`: 6 functions and `deflection_of` | - |
| PRANDTL-MEYER-AND-EXPANSION | `prandtl_meyer`: 5 functions | - |
| FANNO-FLOW-RATIOS | `fanno`: 6 functions | - |
| RAYLEIGH-FLOW-RATIOS | `rayleigh`: 6 functions | - |
| NORMAL-SHOCK-INVERSE | `normal_shock_inverse`: 5 functions | normal shock row |
| OBLIQUE-SHOCK-WAVE-ANGLE | `oblique_wave`: 1 function | oblique angles row |
| FANNO-FLOW-INVERSE | `fanno_inverse`: 4 functions | Fanno row |
| RAYLEIGH-FLOW-INVERSE | `rayleigh_inverse`: 3 functions | Rayleigh row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -6 | C library `capi/`: C functions for all 50 functions in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -6 |
| PYTHON-1 to -4 | Python ctypes bindings in `python/`, all functions in f64 and f32, equal-bit fixture replay, thread checks, checked example, docs/python.md (not published) | C-LIBRARY-1 to -6 |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror: the seed has
  no float mirror of the solver. The scale of each inverse row holds the condition of the root.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for `exp`, `log1p`, `atan2` and `sqrt`, the crate uses `libm`; the factor 4
  covers the difference.
- No comparison with NACA Report 1135 tables or with another gas-dynamics package (not read, not installed,
  nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
