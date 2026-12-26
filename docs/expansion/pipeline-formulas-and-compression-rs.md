# Pipeline formulas and compression (Rust)

Task `COMPRESSIBLE-PIPELINE-FORMULAS-AND-COMPRESSION-RS`. Modules `src/pipeline.rs` and
`src/compression.rs`; specs `spec/pipeline.yaml` and `spec/compression.yaml`; tests
`tests/pipeline.rs` and `tests/compression.rs`; reference values from `tools/oracle/gen_pipeline.py`
(mpmath, 50 digits; the formulas of the task text written a second time).

## Source and status of each formula

The formulas and check values come from the task text, which quotes the documentation page of the Python
library `fluids` (MIT licence), read by the author of the task text on 2026-12-24 (`read: via`). No code of
`fluids` was read. The primary sources the page cites (Menon, Crane TP 410, GPSA, Coelho and Pinho 2007) were
**not read**. The relation `eta_s(eta_p) = [PR^((k-1)/k) - 1]/[PR^((k-1)/(k eta_p)) - 1]` is **derived** for
the task text, and the polytropic efficiency from the exponent is its algebraic inverse. Each pipeline formula
is empirical, for natural gas in the turbulent range, and its constants are rounded unit conversions of
formulas in US units, so the last digits depend on the rounding.

No draft in `docs/sverif/proposed/` or `docs/sverif/expansion.md` names the same functions, so no draft was
moved or renamed.

## Signatures (SI)

```text
enum PipelineFormula { Weymouth, PanhandleA, PanhandleB, SpitzglassHigh, Oliphant, Fritzsche, Muller, Igt }
struct PipelineInput<T> { sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std }
PipelineInput::new(sg, t_avg, length, diameter, p1, p2)   // t_std 288.7 K, p_std 101325 Pa, z_avg 1, efficiency 1, viscosity 1e-5 Pa s
pipeline_flow(formula, &input) -> Result<T, Error>
pipeline_flow_all(&input, &mut [T; 8]) -> Result<(), Error>
pipeline_inlet_pressure / pipeline_outlet_pressure / pipeline_length / pipeline_diameter (formula, &input, q) -> Result<T, Error>
pipeline_flow_u(formula, &input, &PipelineStdDev<T>) -> Result<Uncertain<T>, UncertainError>
pipeline_flow_propagate(formula, &input, [T; 11], Option<&[[T; 11]; 11]>) -> Result<Propagated<T, 11>, UncertainError>
pipeline_flow_budget(formula, &input, &PipelineStdDev<T>) -> Result<[T; 11], UncertainError>

isothermal_work_compression(p1, p2, t, z)
isentropic_work_compression(t1, k, p1, p2, z, eta)
isentropic_t_rise_compression(t1, p1, p2, k, eta)
polytropic_exponent(k, eta_p)       polytropic_efficiency_from_exponent(k, n)
isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)   polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)
compression_power(work_per_mol, molar_flow)   compression_power_mass(work_per_mol, molar_mass, mass_flow)
isothermal_work_compression_u / _propagate    isentropic_work_compression_u / _propagate
```

The efficiency `E` multiplies `Q`. The input order of the `_propagate` arrays is
`sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std`. `pipeline_diameter` is a
closed form except for Spitzglass and Oliphant (bisection of `ln D` on 1e-4 m to 1e3 m).

## Measured accuracy

- The page example (SG 0.693, T 277.15 K, L 160 km, D 0.34 m, 9 MPa to 2 MPa): the eight flows agree with the
  formulas of the task text with the rounded constants to 1e-12 relative, and with the values printed on the
  page to 1e-5 relative (tests `page_example_matches_rounded_constants_and_page`).
- 60 generated cases (D 0.05 m to 1.4 m, L 100 m to 500 km, pressure ratio 1.01 to 21): flow to 1e-12
  relative; each inverse returns its input to 1e-10 relative (test `sixty_cases_and_inverses`).
- Compression check values of the task text agree to 1e-13 relative.
- The gradients of the uncertain forms agree with central differences to 1e-6 relative.
- The page example of `isentropic_t_rise_compression` prints the value for `eta = 1` although the call has
  `eta = 0.78`; tests use `eta = 1` (519.5230938217769) and `eta = 0.78` (585.1629407971499) separately.

## Left out

- `_f32` functions: the functions are generic over `Float`, so `f32` works (test `f32_works`); no separate names.
- `_u` forms of `isentropic_t_rise_compression`, the polytropic functions and the power functions: the
  first-order rule is useful, but they were not written in the time of this task; a later task adds them.
- Elevation change, the compressibility from the composition, and a rule for the choice of a formula.
- The batch, C, and language-folder versions (`capi/` and others): the next tasks do that.
- Rows for these functions in `docs/uncertainty-scope.md` were written by hand, because the generator
  `tools/oracle/gen_uncertainty_scope.py` marks every function "In scope".

## Languages that have the functions now

C and Python (ctypes) have the plain functions, in the same header and module as the nozzle functions, and Go (`go/nozzle.go`, `go/pipeline_formulas.go`, `go/compression_work.go`) and Ada (`ada/src/ricemath_nozzle_pipeline.ads`) have the plain functions. WebAssembly and JavaScript (`wasm/src/nozzle_pipeline.rs`, `m.nozzle`, `m.compression`, `m.pipeline`) have the plain functions. The Excel add-in (`excel/src/nozzle_pipeline.ts`, 29 functions) has the plain functions too. The `_u`, `_propagate` and `_budget` forms and the other languages do not have them yet.
