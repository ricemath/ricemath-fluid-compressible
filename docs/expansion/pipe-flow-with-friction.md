# Pipe flow with friction (Rust module `pipe_flow`)

Gas flow in a long pipe of constant inner diameter: isothermal and adiabatic. Later tasks for the
other languages read this page. All numbers are SI: pressure in Pa, temperature in K, gas constant
`R` in J/(kg K), length and diameter in m, mass flux `G` in kg/(m^2 s), mass flow in kg/s.

The friction factor is the **Darcy** factor `f` (4 times the Fanning factor). The friction parameter
`fanno_friction_parameter` gives `4 f_Fanning L* / D`, which equals `f_Darcy L* / D`. The loss number
is `N = f L / D`; add the loss coefficient `K` of fittings to it.

## Signatures

```rust
pub struct IsothermalFlow<T> { pub mass_flux: T, pub outlet_pressure: T, pub choked: bool }
pub struct AdiabaticFlow<T> {
    pub mass_flux: T, pub mach1: T, pub mach2: T, pub temperature2: T,
    pub outlet_pressure: T, pub choked: bool,
}

pub fn isothermal_choke_pressure_ratio<T: Float>(loss: T) -> Result<T, Error>
pub fn isothermal_mass_flux<T: Float>(p1: T, p2: T, temperature: T, gas_constant: T,
    friction_factor: T, length: T, diameter: T) -> Result<IsothermalFlow<T>, Error>
pub fn isothermal_outlet_pressure<T: Float>(p1: T, mass_flux: T, temperature: T, gas_constant: T,
    friction_factor: T, length: T, diameter: T) -> Result<T, Error>
pub fn isothermal_inlet_pressure<T: Float>(p2: T, mass_flux: T, temperature: T, gas_constant: T,
    friction_factor: T, length: T, diameter: T) -> Result<T, Error>
pub fn adiabatic_mass_flux<T: Float>(gamma: T, p1: T, t1: T, p2: T, gas_constant: T,
    loss: T) -> Result<AdiabaticFlow<T>, Error>
pub fn volumetric_flow_at_reference<T: Float>(mass_flow: T, gas_constant: T,
    reference_pressure: T, reference_temperature: T) -> Result<T, Error>
```

`adiabatic_mass_flux` takes the loss number `f L / D` (Darcy `f`) as one argument, so that the
function stays within the argument limit of the lint rules. The functions need no work memory from
the caller: each solve is a bisection with fixed local variables, and nothing allocates.

## Method

- Isothermal: `G^2 = (p1^2 - p2^2) / (R T (N + 2 ln(p1 / p2)))`. Maximum flux at `p2* = G sqrt(R T)`
  (Mach number `1 / sqrt(k)`). `r = p1 / p2*` solves `N + 2 ln r = r^2 - 1` (bisection on `r - 1`,
  bracket `[0, sqrt(N)]`). Below `p2*` the flux is `p2* / sqrt(R T)` and `choked` is true.
- Adiabatic: `N = F(M1) - F(M2)` and `p2 / p1 = P(M2) / P(M1)` with the Fanno friction parameter and
  pressure ratio of the crate; bisection on `M1` in `(0, Mc]` with `F(Mc) = N`. `G = p1 M1 sqrt(k / (R T1))`,
  `T2 / T1 = T(M2) / T(M1)`. Choked when `p2 / p1 <= 1 / P(Mc)`: then `M1 = Mc` and `M2 = 1`.
- Volume flow: `Q = m R T_ref / p_ref`.

## Measured accuracy

Reference values: `tools/oracle/gen_pipe_flow.py` integrates the momentum equation (isothermal) and the
Fanno differential equations (adiabatic) with scipy DOP853 at `rtol 1e-13`; it shares no code with the
crate. Test `measured_accuracy_against_the_integration` in `tests/pipe_flow.rs` (f64): largest relative
error 3.7e-13 (isothermal flux, outlet and inlet pressure) and 2.8e-15 (adiabatic Mach numbers and
outlet temperature). The other tests of that file use bounds of 1e-9 and looser. The `f32` version
agrees with the `f64` reference to 1e-3 (row 1 of the isothermal rows).

## Left out, with the reason

- Height change, real gas behaviour (compressibility factor, variable `k`), entrance and exit losses
  and fittings: the task names them as outside the model. Add `K` to `f L / D` for fittings.
- Supersonic adiabatic flow: the task asks for a static state in the pipe and the outlet pressure; the
  supersonic branch has a different bracket and is not part of this task. `adiabatic_mass_flux` solves
  the subsonic branch.
- `_u` and `_propagate` forms (uncertainty): the first-order rules exist (the isothermal flux and the
  volume flow are closed formulas), but the `uncertain` module of the crate has forms for fixed inputs of
  one or two numbers; seven-input forms need a new input-array layer. A later task adds them.
  `isothermal_choke_pressure_ratio` has a useful rule too (implicit derivative of `N + 2 ln r = r^2 - 1`).
- `_f32` fixture files: the generic functions run for `f32`; `tests/pipe_flow.rs` checks one row. No
  new row was added to `values_f32.tsv`, because the fixture rule does not let a row change
  `tests/fixtures/`.
- The language ports: the C library (`capi/include/ricemath_fluid_compressible_pipe_flow.h`) and the Python
  module `pipe_flow` (ctypes) have the six functions now. The pyo3 module, C#, Java, Perl, MATLAB and Octave, R,
  Fortran, COBOL and the Excel XLL have not: their pages name the six functions in the line
  `Not in this language`. A later task adds them.
