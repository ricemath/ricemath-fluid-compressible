# Nozzle flow (Rust): COMPRESSIBLE-NOZZLE-FLOW-RS

Module `ricemath_fluid_compressible::nozzle` (`src/nozzle.rs`). Perfect gas, ratio of specific heats `k`,
gas constant `r` in J/(kg K), `p0` in Pa, `t0` in K, areas in m^2. The functions use `isentropic_*`,
`isentropic_mach_from_area_ratio` and `normal_shock_mach_from_total_pressure_ratio`; no relation is written twice.
They give the perfect-gas nozzle relations only; the crate ricemath-combustion gives rocket performance from the
chemistry of the gas. Generic over `Float` (`f32` and `f64`), `no_std`, no allocation, `libm`.

## Signatures (generic `T: Float`)

```rust
pub enum NozzleRegime { Subsonic, ShockInside, Overexpanded, Design, Underexpanded }
pub fn mass_flow_parameter<T>(mach: T, k: T) -> Result<T, Error>
pub fn choked_flow_parameter<T>(k: T) -> Result<T, Error>
pub fn mass_flow<T>(area: T, mach: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error>
pub fn choked_mass_flow<T>(throat_area: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error>
pub fn throat_area_for_mass_flow<T>(mdot: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error>
pub fn critical_pressure_ratio<T>(k: T) -> Result<T, Error>
pub fn discharge_mass_flow<T>(area: T, p0: T, t0: T, back_pressure: T, k: T, r: T, discharge_coefficient: T) -> Result<(T, bool), Error>
pub fn nozzle_pressure_ratios<T>(area_ratio: T, k: T) -> Result<(T, T, T), Error>
pub fn nozzle_regime<T>(area_ratio: T, back_pressure_ratio: T, k: T) -> Result<NozzleRegime, Error>
pub fn nozzle_shock_location<T>(area_ratio: T, back_pressure_ratio: T, k: T) -> Result<(T, T, T, T), Error>
pub fn thrust_coefficient<T>(area_ratio: T, ambient_pressure_ratio: T, k: T) -> Result<T, Error>
pub fn thrust<T>(throat_area: T, p0: T, coefficient: T) -> Result<T, Error>
pub fn characteristic_velocity<T>(t0: T, k: T, r: T) -> Result<T, Error>
pub fn specific_impulse<T>(thrust_coefficient: T, characteristic_velocity: T) -> Result<T, Error>
pub fn choked_mass_flow_u<T>(throat_area: Measured<T>, p0: Measured<T>, t0: Measured<T>, discharge_coefficient: Measured<T>, k: T, r: Measured<T>) -> Result<Uncertain<T>, UncertainError>
pub fn discharge_mass_flow_u<T>(area: Measured<T>, p0: Measured<T>, t0: Measured<T>, back_pressure: T, k: T, r: Measured<T>, discharge_coefficient: Measured<T>) -> Result<Uncertain<T>, UncertainError>
pub fn thrust_u<T>(throat_area: Measured<T>, p0: Measured<T>, coefficient: Measured<T>) -> Result<Uncertain<T>, UncertainError>
```

`nozzle_shock_location` returns `(shock_mach, shock_area_ratio, exit_mach, total_pressure_ratio)`;
`discharge_mass_flow` returns `(mdot, choked)`.

## Notes on the work list

- **Name of the regime type.** The text says `-> Regime`. The crate `Regime` (`Subsonic`/`Supersonic`) is the branch
  choice of the inverse functions and `src/regime.rs` is not changed, so the new type is `NozzleRegime`.
- **Draft names.** `docs/sverif/expansion.md` row C5 proposes `isentropic_mass_flux_parameter(gamma, mach)` and
  describes a "reciprocal-area normalization", that is, a different normalization from `mdot sqrt(R T0)/(A p0)`.
  The two differ in meaning, so `mass_flow_parameter(mach, k)` of this text is built and the draft stays where it is.
  `docs/sverif/proposed/` has no draft of these functions, so no file moved to `spec/`.
- **Spec file.** `tools/check_specs.py` ties a spec to a fixture of `tests/fixtures` and a fixed module list; the
  module is not in that list (as `uncertain_*` and `conical` are not). The citations are therefore here.
- **Choking limit and the derivative.** The task text says the derivative with respect to the back pressure has a jump at the
  choking limit. The flow function `F(x)` has its maximum there, so `F'(x) = 0` and the first derivative is
  continuous; the second derivative has a jump. The docs say this. The back pressure is an exact input of
  `discharge_mass_flow_u`, so the derivative with respect to it is not reported.

## Citations (AGENTS.md section 4)

| Source | Locator | read | Used for |
| --- | --- | --- | --- |
| The task text COMPRESSIBLE-NOZZLE-FLOW-RS | the work list | via: this task | all relations |
| Mass flow = density * speed * area with the isentropic relations | derived for the task text | none | `mass_flow_parameter`, `critical_pressure_ratio`, `discharge_mass_flow`, `nozzle_shock_location`, `thrust_coefficient` |
| Matched thrust coefficient closed form | derived for the task text; not read | none | cross-check in the test of `thrust_coefficient` |
| g0 = 9.80665 m/s^2 | exact by definition | via: this task | `specific_impulse` |
| mpmath 1.3.0 | reference values only | none | `tools/oracle/gen_nozzle.py` |

No source code of another library was read.

## Measured accuracy

`tools/oracle/gen_nozzle.py` (mpmath, 30 digits, its own bisection root finder, shares no code with the crate) writes
`tests/data/nozzle_reference.tsv`: 432 rows with k = 1.1 to 1.67, area ratios 1.001 to 100, back pressures in each
regime. `tests/nozzle.rs` replays them in `f64`: 1e-11 relative for the closed forms and the pressure ratios and
1e-10 for the shock location (1e-8 and 1e-7 at area ratio 1.001, where the shock Mach number is close to 1 and the
problem is ill-conditioned). Check values of the task text are reproduced: for example `r1, r2, r3` at area ratio 2
and `ShockInside` at back pressure ratio 0.7 (shock Mach 1.8627125267658449).

## Left out, with the reason

- `_propagate` forms and the `_f32` twins as separate names: the functions are generic over `Float`, so `f32` is a type
  argument; the three `_u` forms have no correlation input (inputs are independent measurements).
- `_u` forms for the regime, the pressure ratios and the shock location: the first-order rule is not useful at the regime limits
  (the result jumps between regimes) and the shock location has no closed derivative here.
- Root re-exports and `spec/nozzle.yaml`: re-exporting requires every language page to list the names, and those
  folders belong to later tasks. Use the path `ricemath_fluid_compressible::nozzle::`.
- Flow separation in the overexpanded regime, real gas and variable `k`: out of scope.

## Languages that have the functions now

C (`capi/`, header `ricemath_fluid_compressible_nozzle_pipeline.h`) and Python (ctypes, `nozzle_pipeline.py`) have the plain functions, and Go (`go/nozzle.go`, `go/pipeline_formulas.go`, `go/compression_work.go`) and Ada (`ada/src/ricemath_nozzle_pipeline.ads`) have the plain functions. WebAssembly and JavaScript (`wasm/src/nozzle_pipeline.rs`, `m.nozzle`, `m.compression`, `m.pipeline`) have the plain functions. The Excel add-in (`excel/src/nozzle_pipeline.ts`, 29 functions) has the plain functions too. The `_u` forms and the other languages do not have them yet.
