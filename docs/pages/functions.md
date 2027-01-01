# ricemath-fluid-compressible

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

For measured numbers with an uncertainty, read the [guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md). Each function below has a line on its uncertain form.

In Rust the `Measured` type of the `_u` functions is shared by the ricemath libraries (`ricemath_core::measured`); this API change is for release 0.2.0.

## In plain words

This library does the arithmetic of gas flow at high speed. It gives you ready formulas for air that rushes through nozzles, ducts and shock fronts.

New: the [COBOL page](../../cobol/README.md) lists each function with its inputs, units, result and a call, with the 11 shock-polar, conical-shock, reflection and vibrational-gas functions. Its example has real output: pressure ratio 4.5000 and downstream Mach 0.5773 for gamma 1.4 and Mach 2. A function that COBOL cannot offer (the batch functions and the `_propagate` forms) is named on that page with the reason.

New: the [Excel XLL page](../excel-xll.md) lists each function of the Windows add-in. It has the 11 shock-polar, conical-shock, reflection and vibrational-gas functions, and a `_U` form for each function that has an uncertain form in the C library. The `_U` form takes each number with its standard deviation and gives value, std_dev and note in one row of cells. The `_propagate` forms and the `f32` forms are not in the XLL: they need a correlation matrix, a gradient output or a single-precision number, and a worksheet cell has none of these.

**What you can do with it:**
- Find the pressure, temperature and density of moving gas from the values in the tank, for example with [isentropic_pressure_ratio](#isentropic_pressure_ratio).
- Find the <abbr title="The flow speed divided by the speed of sound in the same gas.">Mach number</abbr> from a measured pressure ratio, for example with [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio).
- Find the size of a nozzle throat and exit with [isentropic_area_ratio](#isentropic_area_ratio).
- Find the jump in pressure across a shock with [normal_shock_pressure_ratio](#normal_shock_pressure_ratio).
- Find the turn that a slanted shock gives to a flow with [oblique_shock_deflection](#oblique_shock_deflection).
- Find how a flow speeds up around a corner with [prandtl_meyer_angle](#prandtl_meyer_angle).
- Find the effect of friction in a duct with [fanno_friction_parameter](#fanno_friction_parameter).
- Find the effect of heating in a duct with [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio).

**Who uses it:**
- Aerospace engineers size rocket nozzles and jet engine inlets.
- Wind tunnel operators turn a probe reading into a flight speed.
- Students check the answers of their gas dynamics homework.
- Pipeline and process engineers estimate the choking of a gas line with friction or heat.
- Hobby rocket builders choose a nozzle shape.

**Main topics:**
- [Isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process): flow with no friction, no heat exchange and no shock. It links speed to pressure, temperature and density.
- [Normal shocks](https://en.wikipedia.org/wiki/Normal_shock): a front that stands square to the flow. It slows the flow and raises the pressure.
- [Oblique shocks](https://en.wikipedia.org/wiki/Oblique_shock): a slanted front. It turns the flow around a wedge or a corner.
- [Prandtl-Meyer expansion](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function): a fan of waves that speeds the flow around a convex corner.
- [Fanno flow](https://en.wikipedia.org/wiki/Fanno_flow): flow in a duct of constant area with friction.
- [Rayleigh flow](https://en.wikipedia.org/wiki/Rayleigh_flow): flow in a duct of constant area with heat exchange.

**Worked example:** air moves at twice the speed of sound, so the Mach number is 2. The <abbr title="A number that tells how the gas stores heat. It is about 1.4 for air.">ratio of specific heats</abbr> `gamma` is 1.4. You call `isentropic_pressure_ratio` with `gamma` 1.4 and `mach` 2. The result is about 7.8. The pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow.

The library assumes a <abbr title="A gas with simple properties that do not change with temperature.">perfect gas</abbr>. Each function checks its inputs and returns an error when an input makes no sense.

## Words to know

- **[Mach number](https://en.wikipedia.org/wiki/Mach_number):** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound. Below Mach 1 the flow is subsonic. Above Mach 1 it is supersonic.
- **[Ratio of specific heats (`gamma`)](https://en.wikipedia.org/wiki/Heat_capacity_ratio):** a number that tells how the gas stores heat. It is about 1.4 for air. It must be greater than 1.
- **[Perfect gas](https://en.wikipedia.org/wiki/Ideal_gas):** a gas with simple properties that do not change with temperature.
- **[Stagnation state](https://en.wikipedia.org/wiki/Stagnation_point):** the state of the gas when it is brought to rest without loss. Its values have a zero in the name, for example `p0` and `T0`.
- **[Isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process):** flow with no friction, no heat exchange and no shock.
- **[Throat](https://en.wikipedia.org/wiki/De_Laval_nozzle):** the narrowest part of a nozzle. The Mach number is 1 there in a choked nozzle.
- **[Normal shock](https://en.wikipedia.org/wiki/Normal_shock):** a thin front that stands square to a supersonic flow. The flow slows down across it.
- **[Oblique shock](https://en.wikipedia.org/wiki/Oblique_shock):** a slanted shock front. It forms when supersonic flow meets a wedge or a corner.
- **Wave angle (`beta`):** the angle between a shock and the flow direction.
- **Turning angle (`theta`):** the angle by which a shock turns the flow.
- **Weak and strong shock:** the two shock angles that fit one turn. The weak shock is the usual one.
- **[Prandtl-Meyer expansion](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function):** a fan of waves that speeds up a supersonic flow around a convex corner.
- **[Mach angle](https://en.wikipedia.org/wiki/Mach_wave):** the angle of the faint wave that a supersonic flow makes.
- **[Fanno flow](https://en.wikipedia.org/wiki/Fanno_flow):** flow in a constant-area duct with friction and no heat exchange.
- **[Rayleigh flow](https://en.wikipedia.org/wiki/Rayleigh_flow):** flow in a constant-area duct with heat exchange and no friction.
- **Subsonic and supersonic branch:** the two possible answers of an inverse function. You choose one with `Regime`.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit of angle. 180 degrees are pi radians.
- **[Pitot tube](https://en.wikipedia.org/wiki/Pitot_tube):** a probe that faces the flow and measures its stagnation pressure.
- **Error:** the type that a function returns when it has no answer. `Error::InvalidInput` means that an input is out of range. `Error::NoValue` means that no answer exists. `Error::NoConvergence` means that the solver did not finish.

Every function takes `gamma` first. All ratios have no unit. Every function returns a value or an `Error`.

For a function named `isentropic_pressure_ratio`, the plain form takes `f64`, the `_f32` form takes `f32` and rounds one time, the `_u` form takes measured numbers, and the `_ratio` form takes integers and exact ratios. `_ratio` is exact when its formula uses only integer arithmetic and the result fits; functions with powers return the rounded `f64` result. A 64-bit integer that `f64` cannot hold is an error. For gamma 1.4 and Mach 2, the plain and `_f32` forms return about 7.82445; `_u` carries uncertainty; `_ratio` returns the rounded result for this powered relation. The list is in `docs/number-forms.tsv` in the repository.


The added reading links are English Wikipedia explanations, not formula sources or citations.
A **closed formula** uses a fixed expression rather than repeated guesses.
A **root** is an input that makes an equation hold.
A **bracket** is an interval whose end results surround the target.
**Illinois false position** estimates the next input with a straight line and adjusts a repeatedly retained endpoint.
**Bisection** halves the bracket when a safer step is needed.
**Rounding loss** means that the number type cannot retain all digits of an intermediate result.
**Static** means measured with the moving gas; **total** means the value after bringing that gas to rest without further loss.
**Sonic** means Mach 1; **attached** means the shock meets the corner or cone tip.
**SIMD** means one processor instruction handles several values; **scalar** arithmetic handles them one at a time.
**AVX2** and **NEON** are processor instruction sets that support SIMD.
**Dispatch** selects which implementation runs.

## How the parts fit together

- **Groups:** the functions form six groups: isentropic flow, normal shock, oblique shock with Prandtl-Meyer expansion, Fanno flow, Rayleigh flow and the further models.
- **Usual order:** start with the Mach number of the flow. Call a ratio function of one group to get a result such as a pressure ratio.
- **Feeding results:** the Mach number after a shock, from [normal_shock_mach](#normal_shock_mach), is the input for the isentropic ratios or a duct function.
- **Feeding results:** the Mach number after an oblique shock, from [oblique_shock_downstream_mach](#oblique_shock_downstream_mach), feeds the same functions.
- **Alternatives:** each group has `mach_from` inverse functions, for example [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio). Use them when you know a ratio and need the Mach number.
- **Alternatives:** for a duct, use [fanno_friction_parameter](#fanno_friction_parameter) when friction acts and [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) when heat acts.

![Call map: a Mach number goes into a ratio function of a group and the result goes to an inverse function](../images/call-map.svg)

![The Mach number scale: subsonic below 1, sonic at 1, supersonic above 1](../images/mach-scale.svg)

## Isentropic flow

Isentropic flow is flow with no friction, no heat exchange and no shock. Here the ratios compare the stagnation state (the state when the gas is brought to rest) with the state at a given Mach number.

### isentropic_temperature_ratio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**More detail:** The result compares the temperature at rest with the temperature in the moving gas. The formula adds the heating due to stopping the flow to a ratio of one. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It accepts Mach 0 and above, and reports a result too large for the number type.

**How it fits:** Use [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) to recover the Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [isentropic_temperature_ratio_u](#isentropic_temperature_ratio_u) takes measured numbers; [isentropic_temperature_ratio_propagate](#isentropic_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic.md#isentropic_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (43), p. 616 (PDF p. 5); read: the author of the register read it.

### isentropic_pressure_ratio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**More detail:** The result compares pressure at rest with pressure in the moving gas. The calculation raises the temperature ratio to a power using a logarithm, which undoes an exponential. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. A logarithm evaluated near one reduces rounding loss when gamma is close to one.

**How it fits:** Use [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) when the pressure ratio is known instead of the Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [isentropic_pressure_ratio_u](#isentropic_pressure_ratio_u) takes measured numbers; [isentropic_pressure_ratio_propagate](#isentropic_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic.md#isentropic_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (44), p. 616 (PDF p. 5); read: the author of the register read it.

### isentropic_density_ratio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**More detail:** The result compares density at rest with density in the moving gas. The calculation raises the temperature ratio to a power set by gamma. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. The logarithm form keeps small temperature changes when gamma is near one.

**How it fits:** Combine this with [isentropic_temperature_ratio](#isentropic_temperature_ratio) to relate density, temperature and pressure.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [isentropic_density_ratio_u](#isentropic_density_ratio_u) takes measured numbers; [isentropic_density_ratio_propagate](#isentropic_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic.md#isentropic_density_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (45), p. 616 (PDF p. 5); read: the author of the register read it.

### isentropic_area_ratio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**More detail:** The result compares the local flow area with the area where the same flow would reach Mach 1. The formula balances the amount of gas crossing each area with the change in density and speed. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. Mach must be positive, and both sides of Mach 1 can give the same area ratio.

**How it fits:** Use [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) with a chosen branch to turn a nozzle area ratio into a Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [isentropic_area_ratio_u](#isentropic_area_ratio_u) takes measured numbers; [isentropic_area_ratio_propagate](#isentropic_area_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic.md#isentropic_area_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (80), p. 618 (PDF p. 7), the reciprocal A*/A; read: the author of the register read it.

### isentropic_temperature_ratio_u

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn isentropic_temperature_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_temperature_ratio_propagate

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_pressure_ratio_u

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn isentropic_pressure_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_pressure_ratio_propagate

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_density_ratio_u

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn isentropic_density_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_density_ratio_propagate

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_density_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_area_ratio_u

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn isentropic_area_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### isentropic_area_ratio_propagate

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_area_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### fanno_temperature_ratio_u

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_temperature_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_temperature_ratio_propagate

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_pressure_ratio_u

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_pressure_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_pressure_ratio_propagate

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_density_ratio_u

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_density_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_density_ratio_propagate

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_density_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_velocity_ratio_u

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_velocity_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_velocity_ratio_propagate

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_velocity_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_total_pressure_ratio_u

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_total_pressure_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_total_pressure_ratio_propagate

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_total_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_friction_parameter_u

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Uncertain form:** `pub fn fanno_friction_parameter_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_friction_parameter_propagate

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_friction_parameter_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### fanno_mach_from_friction_parameter_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

**Uncertain form:** `pub fn fanno_mach_from_friction_parameter_u<T: Float>(gamma: Measured<T>, value: Measured<T>, regime: Regime) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range, also `value` near the supersonic limit. At Mach 1 (value 0) the slope is not finite: an error, as there is one output. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

### fanno_mach_from_friction_parameter_propagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_mach_from_friction_parameter_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>, regime: Regime) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range, also `value` near the supersonic limit. At Mach 1 (value 0) the slope is not finite: an error, as there is one output. There is no corner and no jump. The gradient is the implicit derivative of the equation that the plain function solves.

### fanno_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

**Uncertain form:** `pub fn fanno_mach_from_total_pressure_ratio_u<T: Float>(gamma: Measured<T>, value: Measured<T>, regime: Regime) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range. At ratio 1 (Mach 1) the slope is not finite: an error, as there is one output. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

### fanno_mach_from_total_pressure_ratio_propagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_mach_from_total_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>, regime: Regime) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range. At ratio 1 (Mach 1) the slope is not finite: an error, as there is one output. There is no corner and no jump. The gradient is the implicit derivative of the equation that the plain function solves.

### fanno_mach_from_temperature_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

**Uncertain form:** `pub fn fanno_mach_from_temperature_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio between 0 and (gamma + 1) / 2). At the upper limit (Mach 0) the slope is not finite: an error. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

### fanno_mach_from_temperature_ratio_propagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_mach_from_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio between 0 and (gamma + 1) / 2). At the upper limit (Mach 0) the slope is not finite: an error. There is no corner and no jump. The gradient is the implicit derivative of the equation that the plain function solves.

### fanno_mach_from_pressure_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

**Uncertain form:** `pub fn fanno_mach_from_pressure_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

### fanno_mach_from_pressure_ratio_propagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn fanno_mach_from_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range. There is no corner and no jump. The gradient is the implicit derivative of the equation that the plain function solves.

## Isentropic inverses

These functions go the other way. You give a ratio and they give the Mach number.

### isentropic_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**More detail:** The result is the speed divided by the local speed of sound. The calculation removes the unit offset from the temperature ratio and takes a square root. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. A ratio of one gives Mach 0, and a ratio below one has no solution.

**How it fits:** Use [isentropic_temperature_ratio](#isentropic_temperature_ratio) for the forward calculation or to check the recovered Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.

**Uncertain form:** [isentropic_mach_from_temperature_ratio_u](#isentropic_mach_from_temperature_ratio_u) takes measured numbers; [isentropic_mach_from_temperature_ratio_propagate](#isentropic_mach_from_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio at least 1). At ratio 1 (Mach 0) the slope is not finite: an error. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (43), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.

### isentropic_mach_from_temperature_ratio_u

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

**Uncertain form:** `pub fn isentropic_mach_from_temperature_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio at least 1). At ratio 1 (Mach 0) the slope is not finite: an error. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

### isentropic_mach_from_temperature_ratio_propagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_mach_from_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio at least 1). At ratio 1 (Mach 0) the slope is not finite: an error. There is no corner and no jump. The gradient is the implicit derivative of the equation that the plain function solves.

### isentropic_mach_from_pressure_ratio_u

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

**Uncertain form:** `pub fn isentropic_mach_from_pressure_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError>`.

### isentropic_mach_from_pressure_ratio_propagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

**Uncertain form:** `pub fn isentropic_mach_from_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`.

### isentropic_mach_from_area_ratio_propagate

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_mach_from_area_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>,     regime: Regime, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Same method as `isentropic_mach_from_area_ratio`.

### isentropic_mach_from_area_ratio_u

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn isentropic_mach_from_area_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>,     regime: Regime, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Same method as `isentropic_mach_from_area_ratio`.

### isentropic_mach_from_density_ratio_propagate

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn isentropic_mach_from_density_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### isentropic_mach_from_density_ratio_u

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn isentropic_mach_from_density_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_density_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_density_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_density_ratio_u

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_density_ratio_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_density_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_from_density_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_density_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_from_density_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_downstream_mach_propagate

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_from_downstream_mach_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_downstream_mach_u

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_from_downstream_mach_u<T: Float>(     gamma: Measured<T>,     mach2: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_pressure_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_from_pressure_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_from_pressure_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_temperature_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_from_temperature_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_temperature_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_from_temperature_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_from_total_pressure_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_from_total_pressure_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.

### normal_shock_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_from_total_pressure_ratio_u<T: Float>(     gamma: Measured<T>,     ratio: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.

### normal_shock_mach_propagate

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_mach_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_mach_u

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_mach_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_pitot_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_pitot_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_pitot_ratio_u

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_pitot_ratio_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_pressure_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_pressure_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_pressure_ratio_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_temperature_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_temperature_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_temperature_ratio_u

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_temperature_ratio_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### normal_shock_total_pressure_ratio_propagate

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn normal_shock_total_pressure_ratio_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).

### normal_shock_total_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn normal_shock_total_pressure_ratio_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).

### oblique_shock_deflection_propagate

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_deflection_propagate<T: Float>(     values: [T; 3],     std_devs: [T; 3],     correlation: Option<&[[T; 3]; 3]>, ) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### oblique_shock_deflection_u

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Uncertain form:** `pub fn oblique_shock_deflection_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>,     beta: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### oblique_shock_downstream_mach_propagate

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_downstream_mach_propagate<T: Float>(     values: [T; 3],     std_devs: [T; 3],     correlation: Option<&[[T; 3]; 3]>, ) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### oblique_shock_downstream_mach_u

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Uncertain form:** `pub fn oblique_shock_downstream_mach_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>,     beta: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### oblique_shock_max_deflection_propagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_max_deflection_propagate<T: Float>(     values: [T; 2],     std_devs: [T; 2],     correlation: Option<&[[T; 2]; 2]>, ) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### oblique_shock_max_deflection_u

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn oblique_shock_max_deflection_u<T: Float>(     gamma: Measured<T>,     mach: Measured<T>, ) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_pressure_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_pressure_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_temperature_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_temperature_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_density_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_density_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_density_ratio_u

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_density_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_velocity_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_velocity_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_velocity_ratio_u

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_velocity_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### conical_shock_flow_taylor_maccoll_propagate

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn conical_shock_flow_taylor_maccoll_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<ConeFlowPropagated<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The surface of the cone is a root of the velocity component Vt, so the slope is the implicit derivative. Each output has its own standard deviation; an output whose slope is not finite is unavailable with a reason, and the others stay. There is no corner and no jump.

**Sources:** Same method as `conical_shock_flow_taylor_maccoll`. Gap: the Taylor-Maccoll paper was not read; steps not written.

### conical_shock_flow_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Uncertain form:** `pub fn conical_shock_flow_taylor_maccoll_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, beta: Measured<T>) -> Result<ConeFlowUncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The surface of the cone is a root of the velocity component Vt, so the slope is the implicit derivative. Each output has its own standard deviation; an output whose slope is not finite is unavailable with a reason, and the others stay. There is no corner and no jump.

**Sources:** Same method as `conical_shock_flow_taylor_maccoll`. Gap: the Taylor-Maccoll paper was not read; steps not written.

### conical_shock_max_cone_angle_taylor_maccoll_propagate

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn conical_shock_max_cone_angle_taylor_maccoll_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the partial derivative at the wave angle of the largest cone. The search for the peak is not a seam. There is no corner and no jump.

### conical_shock_max_cone_angle_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Uncertain form:** `pub fn conical_shock_max_cone_angle_taylor_maccoll_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the partial derivative at the wave angle of the largest cone. The search for the peak is not a seam. There is no corner and no jump.

### conical_shock_wave_angle_taylor_maccoll_propagate

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn conical_shock_wave_angle_taylor_maccoll_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>, branch: ShockBranch) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that is solved. At the largest attached cone the slope is infinite and the output is unavailable. There is no corner and no jump.

**Sources:** Same method as `conical_shock_wave_angle_taylor_maccoll`. Gap: the Taylor-Maccoll paper was not read; steps not written.

### conical_shock_wave_angle_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Uncertain form:** `pub fn conical_shock_wave_angle_taylor_maccoll_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, cone_angle: Measured<T>, branch: ShockBranch) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that is solved. At the largest attached cone the slope is infinite and the output is unavailable. There is no corner and no jump.

**Sources:** Same method as `conical_shock_wave_angle_taylor_maccoll`. Gap: the Taylor-Maccoll paper was not read; steps not written.

### rayleigh_total_temperature_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_total_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula changes its expression at Mach 1. The value does not step there and both slopes are 0, so the standard deviation is the linear one; within 2 standard deviations of Mach 1 the result has the warning `near_limit` (a corner with step 0). There is no jump.

### rayleigh_total_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_total_temperature_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula changes its expression at Mach 1. The value does not step there and both slopes are 0, so the standard deviation is the linear one; within 2 standard deviations of Mach 1 the result has the warning `near_limit` (a corner with step 0). There is no jump.

### rayleigh_total_pressure_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_total_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_total_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn rayleigh_total_pressure_ratio_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### rayleigh_mach_from_total_temperature_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_mach_from_total_temperature_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>, regime: Regime) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 (and at ratio 0 on the subsonic branch) the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names `ratio`. There is no corner and no jump.

### rayleigh_mach_from_total_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn rayleigh_mach_from_total_temperature_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>, regime: Regime) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 (and at ratio 0 on the subsonic branch) the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names `ratio`. There is no corner and no jump.

### rayleigh_mach_from_total_pressure_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_mach_from_total_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>, regime: Regime) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 and at the subsonic maximum ratio the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### rayleigh_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn rayleigh_mach_from_total_pressure_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>, regime: Regime) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 and at the subsonic maximum ratio the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### rayleigh_mach_from_pressure_ratio_propagate

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn rayleigh_mach_from_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At the largest ratio (Mach 0) the slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### rayleigh_mach_from_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Uncertain form:** `pub fn rayleigh_mach_from_pressure_ratio_u<T: Float>(gamma: Measured<T>, ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At the largest ratio (Mach 0) the slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### end_wall_reflected_shock_pressure_ratio_propagate

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn end_wall_reflected_shock_pressure_ratio_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### end_wall_reflected_shock_pressure_ratio_u

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, incident_mach are measured numbers.

**Uncertain form:** `pub fn end_wall_reflected_shock_pressure_ratio_u<T: Float>(gamma: Measured<T>, incident_mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### shock_polar_velocity_propagate

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn shock_polar_velocity_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<ShockPolarVelocityPropagated<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Same method as `shock_polar_velocity`.

### shock_polar_velocity_u

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Uncertain form:** `pub fn shock_polar_velocity_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, beta: Measured<T>) -> Result<ShockPolarVelocityUncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Same method as `shock_polar_velocity`.

### shock_polar_pressure_propagate

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn shock_polar_pressure_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<ShockPolarPressurePropagated<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Same method as `shock_polar_pressure`.

### shock_polar_pressure_u

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Uncertain form:** `pub fn shock_polar_pressure_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, beta: Measured<T>) -> Result<ShockPolarPressureUncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Same method as `shock_polar_pressure`.

### oblique_shock_regular_reflection_propagate

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_regular_reflection_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>, branch: ShockBranch) -> Result<RegularReflectionPropagated<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The reflected wave angle is the implicit derivative of the deflection equation. At the largest attached turn of the second shock the slope is infinite and the outputs that depend on it are unavailable with a reason; the other outputs stay. The result has the warning `near_limit` naming `mach` when the Mach number between the shocks comes within 2 standard deviations of 1. There is no corner and no jump.

**Sources:** Same method as `oblique_shock_regular_reflection`.

### oblique_shock_regular_reflection_u

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, incident_beta are measured numbers.

**Uncertain form:** `pub fn oblique_shock_regular_reflection_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, incident_beta: Measured<T>, branch: ShockBranch) -> Result<RegularReflectionUncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The reflected wave angle is the implicit derivative of the deflection equation. At the largest attached turn of the second shock the slope is infinite and the outputs that depend on it are unavailable with a reason; the other outputs stay. The result has the warning `near_limit` naming `mach` when the Mach number between the shocks comes within 2 standard deviations of 1. There is no corner and no jump.

**Sources:** Same method as `oblique_shock_regular_reflection`.

### vibrational_gamma_propagate

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn vibrational_gamma_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### vibrational_gamma_u

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, temperature are measured numbers.

**Uncertain form:** `pub fn vibrational_gamma_u<T: Float>(gamma: Measured<T>, theta_v: Measured<T>, temperature: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### vibrational_isentropic_mach_propagate

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn vibrational_isentropic_mach_propagate<T: Float>(values: [T; 4], std_devs: [T; 4], correlation: Option<&[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At equal temperatures the Mach number is 0 and its slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### vibrational_isentropic_mach_u

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

**Uncertain form:** `pub fn vibrational_isentropic_mach_u<T: Float>(gamma: Measured<T>, theta_v: Measured<T>, total_temperature: Measured<T>, temperature: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At equal temperatures the Mach number is 0 and its slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### vibrational_isentropic_pressure_ratio_propagate

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn vibrational_isentropic_pressure_ratio_propagate<T: Float>(values: [T; 4], std_devs: [T; 4], correlation: Option<&[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### vibrational_isentropic_pressure_ratio_u

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

**Uncertain form:** `pub fn vibrational_isentropic_pressure_ratio_u<T: Float>(gamma: Measured<T>, theta_v: Measured<T>, total_temperature: Measured<T>, temperature: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### vibrational_normal_shock_propagate

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn vibrational_normal_shock_propagate<T: Float>(values: [T; 4], std_devs: [T; 4], correlation: Option<&[[T; 4]; 4]>) -> Result<VibrationalShockPropagated<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the energy equation. At Mach 1 the slope is the physical right derivative. There is no corner and no jump.

**Sources:** Same method as `vibrational_normal_shock`.

### vibrational_normal_shock_u

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, mach, temperature are measured numbers.

**Uncertain form:** `pub fn vibrational_normal_shock_u<T: Float>(gamma: Measured<T>, theta_v: Measured<T>, mach: Measured<T>, temperature: Measured<T>) -> Result<VibrationalShockUncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the energy equation. At Mach 1 the slope is the physical right derivative. There is no corner and no jump.

**Sources:** Same method as `vibrational_normal_shock`.

### prandtl_meyer_angle_propagate

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn prandtl_meyer_angle_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach sqrt(5)/2. Within 2 standard deviations of that Mach number the result has the warning `near_limit` and its standard deviation grows by the step of the value (a corner); when the step is larger than 0.01 times the standard deviation the output is unavailable (a jump).

### prandtl_meyer_angle_u

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn prandtl_meyer_angle_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach sqrt(5)/2. Within 2 standard deviations of that Mach number the result has the warning `near_limit` and its standard deviation grows by the step of the value (a corner); when the step is larger than 0.01 times the standard deviation the output is unavailable (a jump).

### prandtl_meyer_max_angle_propagate

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn prandtl_meyer_max_angle_propagate<T: Float>(values: [T; 1], std_devs: [T; 1], correlation: Option<&[[T; 1]; 1]>) -> Result<Propagated<T, 1>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### prandtl_meyer_max_angle_u

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

**Uncertain form:** `pub fn prandtl_meyer_max_angle_u<T: Float>(gamma: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### prandtl_meyer_mach_propagate

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn prandtl_meyer_mach_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At nu = 0 the slope in nu is infinite, so an uncertain nu there gives no result. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle.

### prandtl_meyer_mach_u

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

**Uncertain form:** `pub fn prandtl_meyer_mach_u<T: Float>(gamma: Measured<T>, nu: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At nu = 0 the slope in nu is infinite, so an uncertain nu there gives no result. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle.

### expansion_fan_mach_propagate

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn expansion_fan_mach_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near it the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite.

### expansion_fan_mach_u

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

**Uncertain form:** `pub fn expansion_fan_mach_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, turn: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near it the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite.

### mach_angle_propagate

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn mach_angle_propagate<T: Float>(values: [T; 1], std_devs: [T; 1], correlation: Option<&[[T; 1]; 1]>) -> Result<Propagated<T, 1>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope is infinite: an uncertain Mach number there gives no result.

### mach_angle_u

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

**Uncertain form:** `pub fn mach_angle_u<T: Float>(mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope is infinite: an uncertain Mach number there gives no result.

### oblique_shock_max_deflection_wave_angle_propagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_max_deflection_wave_angle_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### oblique_shock_max_deflection_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn oblique_shock_max_deflection_wave_angle_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### oblique_shock_sonic_wave_angle_propagate

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_sonic_wave_angle_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### oblique_shock_sonic_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn oblique_shock_sonic_wave_angle_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### oblique_shock_sonic_deflection_propagate

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_sonic_deflection_propagate<T: Float>(values: [T; 2], std_devs: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula has no seam; at Mach 1 the slope is 0. Every output is available; there is no corner and no jump.

### oblique_shock_sonic_deflection_u

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Uncertain form:** `pub fn oblique_shock_sonic_deflection_u<T: Float>(gamma: Measured<T>, mach: Measured<T>) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula has no seam; at Mach 1 the slope is 0. Every output is available; there is no corner and no jump.

### oblique_shock_wave_angle_propagate

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Uncertain form:** `pub fn oblique_shock_wave_angle_propagate<T: Float>(values: [T; 3], std_devs: [T; 3], correlation: Option<&[[T; 3]; 3]>, branch: ShockBranch) -> Result<Propagated<T, 3>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The derivative is the implicit derivative of the equation that is solved. The range of theta ends at the largest attached deflection; nearer than 2 standard deviations gives the warning. The formula has no seam; the branch stays a plain argument.

**Sources:** Same method as `oblique_shock_wave_angle`.

### oblique_shock_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

**Uncertain form:** `pub fn oblique_shock_wave_angle_u<T: Float>(gamma: Measured<T>, mach: Measured<T>, theta: Measured<T>, branch: ShockBranch) -> Result<Uncertain<T>, UncertainError>`. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The derivative is the implicit derivative of the equation that is solved. The range of theta ends at the largest attached deflection; nearer than 2 standard deviations gives the warning. The formula has no seam; the branch stays a plain argument.

**Sources:** Same method as `oblique_shock_wave_angle`.

### isentropic_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**More detail:** The result is the Mach number that produces the given pressure ratio. The calculation undoes the power law with a logarithm and an exponential. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It evaluates the exponential minus one directly to keep small differences when gamma is near one.

**How it fits:** Use [isentropic_pressure_ratio](#isentropic_pressure_ratio) to calculate the ratio from a known Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.

**Uncertain form:** [isentropic_mach_from_pressure_ratio_u](#isentropic_mach_from_pressure_ratio_u) takes measured numbers; [isentropic_mach_from_pressure_ratio_propagate](#isentropic_mach_from_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. 

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (44), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.

### isentropic_mach_from_density_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**More detail:** The result is the Mach number that produces the given density ratio. The calculation undoes the power law with a logarithm and an exponential. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It evaluates the exponential minus one directly to keep small differences when gamma is near one.

**How it fits:** Use [isentropic_density_ratio](#isentropic_density_ratio) to calculate the ratio from a known Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the density ratio.

**Uncertain form:** [isentropic_mach_from_density_ratio_u](#isentropic_mach_from_density_ratio_u) takes measured numbers; [isentropic_mach_from_density_ratio_propagate](#isentropic_mach_from_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_density_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (45), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.

### isentropic_mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**More detail:** The result is the Mach number on the chosen side of Mach 1. The solver keeps two Mach numbers whose area ratios surround the target, then narrows that interval. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The branches meet at a ratio of one, where small ratio errors can cause larger Mach errors.

**How it fits:** Use [isentropic_area_ratio](#isentropic_area_ratio) to compute an area ratio before choosing a branch for this inverse call.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

**Uncertain form:** [isentropic_mach_from_area_ratio_u](#isentropic_mach_from_area_ratio_u) takes measured numbers; [isentropic_mach_from_area_ratio_propagate](#isentropic_mach_from_area_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: algorithm. Method: `docs/methods/isentropic_inverse.md#isentropic_mach_from_area_ratio`. formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (80), p. 618 (PDF p. 7), inverted for M by the solver; read: the author of the register read it.

## Normal shock

A normal shock is a thin front that stands square to a supersonic flow. The flow slows down, and its pressure, density and temperature jump up. The input Mach number is the Mach number before the shock.

### normal_shock_mach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**More detail:** The result is the Mach number just after a shock that faces the flow squarely. The formula balances mass, momentum and energy on the two sides. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The upstream Mach number must be at least one, and Mach 1 gives no change.

**How it fits:** Use [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) when the downstream Mach number is measured instead.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.

**Uncertain form:** [normal_shock_mach_u](#normal_shock_mach_u) takes measured numbers; [normal_shock_mach_propagate](#normal_shock_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_mach`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (96), p. 619 (PDF p. 8); read: the author of the register read it.

### normal_shock_pressure_ratio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**More detail:** The result is the pressure after the shock divided by the pressure before it. The calculation measures how far the squared upstream Mach number is above one. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. Mach 1 gives a ratio of one, and larger upstream Mach numbers raise the pressure.

**How it fits:** Use [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) to infer the upstream Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.

**Uncertain form:** [normal_shock_pressure_ratio_u](#normal_shock_pressure_ratio_u) takes measured numbers; [normal_shock_pressure_ratio_propagate](#normal_shock_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (93), p. 619 (PDF p. 8); read: the author of the register read it.

### normal_shock_density_ratio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**More detail:** The result is the density after the shock divided by the density before it. The formula relates compression to the upstream Mach number and gamma. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The density ratio approaches a finite upper limit as the upstream Mach number grows.

**How it fits:** Use [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) to infer the upstream Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.

**Uncertain form:** [normal_shock_density_ratio_u](#normal_shock_density_ratio_u) takes measured numbers; [normal_shock_density_ratio_propagate](#normal_shock_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_density_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (94), p. 619 (PDF p. 8); read: the author of the register read it.

### normal_shock_temperature_ratio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**More detail:** The result is the absolute temperature after the shock divided by the absolute temperature before it. The calculation divides the pressure ratio by the density ratio, using the perfect-gas law. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. Mach 1 gives a ratio of one, and large results must fit the number type.

**How it fits:** Use [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) to infer the upstream Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula, the pressure ratio divided by the density ratio.

**Uncertain form:** [normal_shock_temperature_ratio_u](#normal_shock_temperature_ratio_u) takes measured numbers; [normal_shock_temperature_ratio_propagate](#normal_shock_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (95), p. 619 (PDF p. 8); read: the author of the register read it.

### normal_shock_total_pressure_ratio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**More detail:** The result measures how much pressure at rest remains after the shock. The calculation combines the compression with the loss that prevents the gas from returning to its original state. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. A very small result can round to zero.

**How it fits:** Use [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) to infer the upstream Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

**Uncertain form:** [normal_shock_total_pressure_ratio_u](#normal_shock_total_pressure_ratio_u) takes measured numbers; [normal_shock_total_pressure_ratio_propagate](#normal_shock_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_total_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (99), p. 619 (PDF p. 8); read: the author of the register read it.

### normal_shock_pitot_ratio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**More detail:** The result compares the pressure at rest behind the shock with the static pressure ahead of it. The formula combines the shock pressure rise with the pressure rise from stopping the downstream flow. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The upstream Mach number must be at least one, so this call describes the supersonic probe relation.

**How it fits:** Use [isentropic_pressure_ratio](#isentropic_pressure_ratio) for a probe calculation without a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.

**Uncertain form:** [normal_shock_pitot_ratio_u](#normal_shock_pitot_ratio_u) takes measured numbers; [normal_shock_pitot_ratio_propagate](#normal_shock_pitot_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_pitot_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (100), p. 619 (PDF p. 8), Rayleigh pitot formula; read: the author of the register read it.

## Normal shock inverses

These functions give the Mach number before a straight shock when you know a result of the shock.

### normal_shock_mach_from_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**More detail:** The result is the upstream Mach number that gives the measured pressure ratio. The calculation rearranges the pressure jump and takes a square root. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The ratio must be at least one, with one giving Mach 1.

**How it fits:** Use [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) to predict the ratio from a known upstream Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.

**Uncertain form:** [normal_shock_mach_from_pressure_ratio_u](#normal_shock_mach_from_pressure_ratio_u) takes measured numbers; [normal_shock_mach_from_pressure_ratio_propagate](#normal_shock_mach_from_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (105), p. 620 (PDF p. 9); read: the author of the register read it.

### normal_shock_mach_from_density_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**More detail:** The result is the upstream Mach number that gives the measured density ratio. The calculation rearranges the compression formula and takes a square root. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The finite density limit is excluded, and rounding near it can hide a valid finite Mach number.

**How it fits:** Use [normal_shock_density_ratio](#normal_shock_density_ratio) to predict the ratio from a known upstream Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range gives `Error::NoValue`.

**Method:** Inverts the closed formula of the density ratio.

**Uncertain form:** [normal_shock_mach_from_density_ratio_u](#normal_shock_mach_from_density_ratio_u) takes measured numbers; [normal_shock_mach_from_density_ratio_propagate](#normal_shock_mach_from_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_density_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (94), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.

### normal_shock_mach_from_temperature_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**More detail:** The result is the upstream Mach number that gives the measured temperature ratio. The calculation solves a quadratic equation, an equation with a squared unknown, for the squared Mach number. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The ratio must be at least one and must use absolute temperatures.

**How it fits:** Use [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) to predict the ratio from a known upstream Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.

**Uncertain form:** [normal_shock_mach_from_temperature_ratio_u](#normal_shock_mach_from_temperature_ratio_u) takes measured numbers; [normal_shock_mach_from_temperature_ratio_propagate](#normal_shock_mach_from_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (95), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.

### normal_shock_mach_from_downstream_mach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**More detail:** The result is the Mach number before a normal shock. The calculation reverses the downstream-Mach formula using a square root. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. The downstream Mach number must exceed its infinite-upstream-speed limit and be at most one.

**How it fits:** Use [normal_shock_mach](#normal_shock_mach) when the upstream Mach number is already known.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `mach2` is outside its allowed range (`Error::InvalidInput`). A `mach2` outside the interval gives `Error::NoValue`.

**Method:** Inverts the closed formula of the downstream Mach number.

**Uncertain form:** [normal_shock_mach_from_downstream_mach_u](#normal_shock_mach_from_downstream_mach_u) takes measured numbers; [normal_shock_mach_from_downstream_mach_propagate](#normal_shock_mach_from_downstream_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_downstream_mach`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (96), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.

### normal_shock_mach_from_total_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**More detail:** The result is the upstream Mach number that gives the measured total pressure ratio. The solver narrows an interval whose pressure-loss ratios surround the target. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The ratio must be greater than zero and at most one, and one gives Mach 1.

**How it fits:** Use [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) to predict the ratio from a known upstream Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above 1 gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

**Uncertain form:** [normal_shock_mach_from_total_pressure_ratio_u](#normal_shock_mach_from_total_pressure_ratio_u) takes measured numbers; [normal_shock_mach_from_total_pressure_ratio_propagate](#normal_shock_mach_from_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.

**Sources:** Kind: algorithm. Method: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_total_pressure_ratio`. formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (99), p. 619 (PDF p. 8), inverted for M1 by the solver; read: the author of the register read it.

## Oblique shock

An oblique shock is a slanted shock front. It forms when supersonic flow meets a wedge or a corner that turns it. Angles are in radians (180 degrees are pi radians).

### oblique_shock_deflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**More detail:** The result is the angle through which a slanted shock turns the flow. The formula uses the part of the incoming speed that crosses the shock face. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. A wave angle below the Mach angle cannot produce a shock.

**How it fits:** Use [oblique_shock_wave_angle](#oblique_shock_wave_angle) when the required turn is known and the wave angle is unknown.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian).

**It fails when:**
- An input is outside its allowed range (`Error::InvalidInput`).
- The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`).

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

**Uncertain form:** [oblique_shock_deflection_u](#oblique_shock_deflection_u) takes measured numbers; [oblique_shock_deflection_propagate](#oblique_shock_deflection_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/oblique.md#oblique_shock_deflection`.

### oblique_shock_downstream_mach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**More detail:** The result is the Mach number after the slanted shock. The calculation applies a normal shock to the speed crossing the front, then accounts for the new flow direction. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The wave angle must be at least the Mach angle, and angles use radians.

**How it fits:** Call [oblique_shock_deflection](#oblique_shock_deflection) with the same inputs to obtain the new flow direction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit).

**It fails when:**
- An input is outside its allowed range (`Error::InvalidInput`).
- The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`).

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

**Uncertain form:** [oblique_shock_downstream_mach_u](#oblique_shock_downstream_mach_u) takes measured numbers; [oblique_shock_downstream_mach_propagate](#oblique_shock_downstream_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/oblique.md#oblique_shock_downstream_mach`.

### oblique_shock_max_deflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**More detail:** The result is the largest turn that an attached slanted shock can produce. The formula finds the peak of the turning-angle relation. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation avoids subtracting nearly equal values near upstream Mach 1.

**How it fits:** Use [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) to locate the wave angle at this limit.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula for the maximum of the turning angle.

**Uncertain form:** [oblique_shock_max_deflection_u](#oblique_shock_max_deflection_u) takes measured numbers; [oblique_shock_max_deflection_propagate](#oblique_shock_max_deflection_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_max_deflection`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (168) with Eq. (138), p. 624 and p. 621 (PDF p. 13, 10); approximation Eq. (170); read: the author of the register read it.

### oblique_shock_max_deflection_wave_angle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**More detail:** The result is the wave angle at the largest attached turn. The formula finds where increasing the wave angle stops increasing the turn. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation avoids subtracting nearly equal values near upstream Mach 1.

**How it fits:** Use [oblique_shock_max_deflection](#oblique_shock_max_deflection) for the turning angle at this wave angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula for the shock angle at the maximum turn.

**Uncertain form:** [oblique_shock_max_deflection_wave_angle_u](#oblique_shock_max_deflection_wave_angle_u) takes measured numbers; [oblique_shock_max_deflection_wave_angle_propagate](#oblique_shock_max_deflection_wave_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

**Sources:** Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_max_deflection_wave_angle`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (168), p. 624 (PDF p. 13); read: the author of the register read it.

### oblique_shock_sonic_wave_angle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**More detail:** The result is the wave angle that leaves the downstream flow at the speed of sound. The formula imposes downstream Mach 1 on the slanted-shock relations. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation avoids subtracting nearly equal values near upstream Mach 1.

**How it fits:** Use [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) for the corresponding turn.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

**Uncertain form:** [oblique_shock_sonic_wave_angle_u](#oblique_shock_sonic_wave_angle_u) takes measured numbers; [oblique_shock_sonic_wave_angle_propagate](#oblique_shock_sonic_wave_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

**Sources:** Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_sonic_wave_angle`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (167), p. 624 (PDF p. 13); read: the author of the register read it.

### oblique_shock_sonic_deflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**More detail:** The result is the turn that leaves the downstream flow at the speed of sound. The calculation finds the sonic wave angle and evaluates the turning relation there. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation avoids subtracting nearly equal values near upstream Mach 1.

**How it fits:** Use [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) for the matching wave angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

**Uncertain form:** [oblique_shock_sonic_deflection_u](#oblique_shock_sonic_deflection_u) takes measured numbers; [oblique_shock_sonic_deflection_propagate](#oblique_shock_sonic_deflection_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula has no seam; at Mach 1 the slope is 0. Every output is available; there is no corner and no jump.

**Sources:** Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_sonic_deflection`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (167) with Eq. (138), p. 624 and p. 621 (PDF p. 13, 10); read: the author of the register read it.

## Oblique shock wave angle

This function finds the shock angle from the turn. It is the usual design question for a wedge.

### oblique_shock_wave_angle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**More detail:** The result is the weak or strong wave angle that produces the chosen turn. The solver narrows an interval on one side of the maximum-turn wave angle. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. A turn above the attached-shock limit has no solution, and accuracy is sensitive to the input near that limit.

**How it fits:** Call [oblique_shock_max_deflection](#oblique_shock_max_deflection) to check the attached-shock limit before choosing a turn.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`ShockBranch::Weak` or `ShockBranch::Strong`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose.

**It fails when:**
- `gamma`, `mach` or `theta` is outside its allowed range (`Error::InvalidInput`).
- `theta` is above the largest turn, so the shock is detached (`Error::NoValue`).
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

**Uncertain form:** [oblique_shock_wave_angle_u](#oblique_shock_wave_angle_u) takes measured numbers; [oblique_shock_wave_angle_propagate](#oblique_shock_wave_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The derivative is the implicit derivative of the equation that is solved. The range of theta ends at the largest attached deflection; nearer than 2 standard deviations gives the warning. The formula has no seam; the branch stays a plain argument.

**Sources:** Kind: algorithm. Method: `docs/methods/oblique_wave.md#oblique_shock_wave_angle`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (138), p. 621 (PDF p. 10) and Eq. (150a-b), p. 622 (PDF p. 11); read: the author of the register read it.

## Prandtl-Meyer expansion

A Prandtl-Meyer expansion is a fan of waves. Supersonic flow makes it when it turns around a convex corner. The flow speeds up and the pressure drops.

### prandtl_meyer_angle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**More detail:** The result measures how far a supersonic flow has expanded from Mach 1. The formula adds the small turns needed to accelerate the gas without a shock. The [Prandtl-Meyer relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies the method. A series of powers avoids subtracting nearly equal terms near Mach 1.

**How it fits:** Use [prandtl_meyer_mach](#prandtl_meyer_mach) to recover the Mach number from this angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [prandtl_meyer_angle_u](#prandtl_meyer_angle_u) takes measured numbers; [prandtl_meyer_angle_propagate](#prandtl_meyer_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach sqrt(5)/2. Within 2 standard deviations of that Mach number the result has the warning `near_limit` and its standard deviation grows by the step of the value (a corner); when the step is larger than 0.01 times the standard deviation the output is unavailable (a jump).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_angle`.

### prandtl_meyer_max_angle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**More detail:** The result is the limiting expansion angle as the Mach number grows without bound. The formula evaluates the infinite-speed limit of the expansion relation. The [Prandtl-Meyer relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies the method. Only gamma is needed, and the inverse relation excludes this limiting angle.

**How it fits:** Compare an angle with this limit before calling [prandtl_meyer_mach](#prandtl_meyer_mach).

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian).

**It fails when:**
- `gamma` is outside its allowed range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Method:** Closed formula of gamma: the angle at infinite Mach number.

**Uncertain form:** [prandtl_meyer_max_angle_u](#prandtl_meyer_max_angle_u) takes measured numbers; [prandtl_meyer_max_angle_propagate](#prandtl_meyer_max_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_max_angle`.

### prandtl_meyer_mach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**More detail:** The result is the Mach number whose expansion angle matches the input. The solver narrows a Mach interval whose expansion angles surround the target. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Zero gives Mach 1, and the angle must stay below the infinite-speed limit.

**How it fits:** Use [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) to find the excluded upper bound for the input angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1.

**It fails when:**
- `gamma` or `nu` is outside its allowed range (`Error::InvalidInput`).
- `nu` is at or above the limit angle (`Error::NoValue`).
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

**Uncertain form:** [prandtl_meyer_mach_u](#prandtl_meyer_mach_u) takes measured numbers; [prandtl_meyer_mach_propagate](#prandtl_meyer_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At nu = 0 the slope in nu is infinite, so an uncertain nu there gives no result. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_mach`.

### expansion_fan_mach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**More detail:** The result is the Mach number after the flow turns around a convex corner. The calculation adds the turn to the incoming expansion angle, then solves for the new Mach number. The [Prandtl-Meyer relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies the method. The combined angle must remain below the infinite-speed limit.

**How it fits:** Use [prandtl_meyer_angle](#prandtl_meyer_angle) to inspect the incoming expansion angle before adding a turn.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit).

**It fails when:**
- An input is outside its allowed range (`Error::InvalidInput`).
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`Error::NoValue`).
- The solver does not finish (`Error::NoConvergence`).

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

**Uncertain form:** [expansion_fan_mach_u](#expansion_fan_mach_u) takes measured numbers; [expansion_fan_mach_propagate](#expansion_fan_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near it the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#expansion_fan_mach`.

### mach_angle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**More detail:** The result is the angle of a very weak disturbance relative to the supersonic flow. The calculation finds the angle whose sine is the reciprocal of the Mach number. The [Mach-wave geometry](https://en.wikipedia.org/wiki/Mach_wave) supplies the method. Mach must be at least one, and a form based on both angle coordinates retains accuracy near Mach 1.

**How it fits:** This is the lower wave-angle limit used by [oblique_shock_wave_angle](#oblique_shock_wave_angle) on the weak branch.

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

**It fails when:**
- `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Method:** The arcsine of one over the Mach number.

**Uncertain form:** [mach_angle_u](#mach_angle_u) takes measured numbers; [mach_angle_propagate](#mach_angle_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope is infinite: an uncertain Mach number there gives no result.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/prandtl_meyer.md#mach_angle`.

## Fanno flow

Fanno flow is flow in a constant-area duct with wall friction and no heat exchange. Friction pushes the flow toward Mach 1. Each ratio compares the state with the reference state at Mach 1 (marked with a star).

### fanno_temperature_ratio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**More detail:** The result compares the local temperature with the temperature at the sonic reference state. Energy conservation relates the temperature drop to the increase in squared Mach number. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive, and the ratio is one at Mach 1.

**How it fits:** Use [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) to recover the Mach number from this result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_temperature_ratio_u](#fanno_temperature_ratio_u) takes measured numbers; [fanno_temperature_ratio_propagate](#fanno_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**More detail:** The result compares local pressure with pressure at the sonic reference state. The formula combines the temperature change with the speed change in the constant-area duct. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive, and the ratio is one at Mach 1.

**How it fits:** Use [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) to recover the Mach number from this result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_pressure_ratio_u](#fanno_pressure_ratio_u) takes measured numbers; [fanno_pressure_ratio_propagate](#fanno_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**More detail:** The result compares local density with density at the sonic reference state. Mass conservation makes this ratio the reciprocal of the velocity ratio. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive, and the ratio is one at Mach 1.

**How it fits:** Use [fanno_velocity_ratio](#fanno_velocity_ratio) to check the matching mass-conservation relation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_density_ratio_u](#fanno_density_ratio_u) takes measured numbers; [fanno_density_ratio_propagate](#fanno_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_density_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**More detail:** The result compares local speed with speed at the sonic reference state. The formula combines the Mach number with the square root of the temperature ratio. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive, and the ratio is one at Mach 1.

**How it fits:** Use [fanno_density_ratio](#fanno_density_ratio) to check the matching mass-conservation relation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_velocity_ratio_u](#fanno_velocity_ratio_u) takes measured numbers; [fanno_velocity_ratio_propagate](#fanno_velocity_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_velocity_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**More detail:** The result compares local pressure at rest with its value at the sonic reference state. The same algebra as the isentropic area ratio gives this Fanno ratio. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The minimum is one at Mach 1, and two branches can give the same larger ratio.

**How it fits:** Use [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) to recover the Mach number from this result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_total_pressure_ratio_u](#fanno_total_pressure_ratio_u) takes measured numbers; [fanno_total_pressure_ratio_propagate](#fanno_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_total_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_friction_parameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**More detail:** The result measures the friction length left before the duct flow reaches Mach 1. The formula combines a speed term with a logarithm of the temperature and speed terms. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. It evaluates the small terms near Mach 1 with a series to reduce rounding loss.

**How it fits:** Use [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) to recover the Mach number from this result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [fanno_friction_parameter_u](#fanno_friction_parameter_u) takes measured numbers; [fanno_friction_parameter_propagate](#fanno_friction_parameter_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

**Sources:** Kind: textbook. Method: `docs/methods/fanno.md#fanno_friction_parameter`. formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only. Gap: no source read for the method; numeric solution or derivation not written.

## Fanno inverses

These functions give the Mach number when you know a Fanno result.

### fanno_mach_from_friction_parameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**More detail:** The result is the Mach number that gives the supplied Fanno friction parameter. The solver narrows an interval on the chosen side of Mach 1. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Zero gives Mach 1, and the supersonic branch excludes its finite upper limit.

**How it fits:** Use [fanno_friction_parameter](#fanno_friction_parameter) for the forward calculation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or the input value is outside its allowed range (`Error::InvalidInput`). A supersonic value at or above the limit gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the friction parameter formula with a bracketing solver.

**Uncertain form:** [fanno_mach_from_friction_parameter_u](#fanno_mach_from_friction_parameter_u) takes measured numbers; [fanno_mach_from_friction_parameter_propagate](#fanno_mach_from_friction_parameter_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range, also `value` near the supersonic limit. At Mach 1 (value 0) the slope is not finite: an error, as there is one output. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

**Sources:** Kind: algorithm. Method: `docs/methods/fanno_inverse.md#fanno_mach_from_friction_parameter`. formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only. Gap: no source read for the method; numeric solution or derivation not written.

### fanno_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**More detail:** The result is the Mach number that gives the supplied Fanno total pressure ratio. The solver uses the same area-ratio formula as the isentropic inverse. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. A ratio of one gives Mach 1 on both branches, and smaller ratios have no solution.

**How it fits:** Use [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) for the forward calculation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.

**Uncertain form:** [fanno_mach_from_total_pressure_ratio_u](#fanno_mach_from_total_pressure_ratio_u) takes measured numbers; [fanno_mach_from_total_pressure_ratio_propagate](#fanno_mach_from_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `value` plus or minus 2 standard deviations leaves its range. At ratio 1 (Mach 1) the slope is not finite: an error, as there is one output. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

**Sources:** Kind: algorithm. Method: `docs/methods/fanno_inverse.md#fanno_mach_from_total_pressure_ratio`. formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only. Gap: no source read for the method; numeric solution or derivation not written.

### fanno_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**More detail:** The result is the Mach number that gives the supplied Fanno temperature ratio. The calculation reverses the temperature formula with a square root. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The ratio must be positive and less than half the sum of gamma and one.

**How it fits:** Use [fanno_temperature_ratio](#fanno_temperature_ratio) for the forward calculation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above (gamma + 1) / 2 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.

**Uncertain form:** [fanno_mach_from_temperature_ratio_u](#fanno_mach_from_temperature_ratio_u) takes measured numbers; [fanno_mach_from_temperature_ratio_propagate](#fanno_mach_from_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range (ratio between 0 and (gamma + 1) / 2). At the upper limit (Mach 0) the slope is not finite: an error. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno_inverse.md#fanno_mach_from_temperature_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

### fanno_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**More detail:** The result is the Mach number that gives the supplied Fanno pressure ratio. The calculation rearranges the pressure formula and uses a square root without subtracting nearly equal terms. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The ratio must be positive, and a ratio of one gives Mach 1.

**How it fits:** Use [fanno_pressure_ratio](#fanno_pressure_ratio) for the forward calculation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.

**Uncertain form:** [fanno_mach_from_pressure_ratio_u](#fanno_mach_from_pressure_ratio_u) takes measured numbers; [fanno_mach_from_pressure_ratio_propagate](#fanno_mach_from_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `ratio` plus or minus 2 standard deviations leaves its range. There is no corner and no jump. Exact inputs at such a point give the plain value with standard deviation 0.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/fanno_inverse.md#fanno_mach_from_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.

## Rayleigh flow

Rayleigh flow is flow in a constant-area duct with heat added or removed and no friction. Heat pushes the flow toward Mach 1. Each ratio compares the state with the reference state at Mach 1 (marked with a star).

### rayleigh_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**More detail:** The result compares local pressure with pressure at the sonic reference state. Momentum conservation gives a ratio that falls as squared Mach number grows. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach 0 is allowed, and the ratio is one at Mach 1.

**How it fits:** Use [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) to recover the Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_pressure_ratio_u](#rayleigh_pressure_ratio_u) takes measured numbers; [rayleigh_pressure_ratio_propagate](#rayleigh_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_pressure_ratio`.

### rayleigh_temperature_ratio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**More detail:** The result compares local temperature with temperature at the sonic reference state. The formula combines pressure and density changes from momentum and mass conservation. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. The largest static temperature occurs at Mach one divided by the square root of gamma, so Mach 1 is not its peak.

**How it fits:** Use [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) to compare the related sonic-reference ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_temperature_ratio_u](#rayleigh_temperature_ratio_u) takes measured numbers; [rayleigh_temperature_ratio_propagate](#rayleigh_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_temperature_ratio`.

### rayleigh_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**More detail:** The result compares local density with density at the sonic reference state. Mass and momentum conservation relate the density to the squared Mach number. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach must be positive because the density ratio grows without bound toward Mach 0.

**How it fits:** Use [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) to compare the related sonic-reference ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_density_ratio_u](#rayleigh_density_ratio_u) takes measured numbers; [rayleigh_density_ratio_propagate](#rayleigh_density_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_density_ratio`.

### rayleigh_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**More detail:** The result compares local speed with speed at the sonic reference state. Mass conservation makes it the reciprocal of the density ratio when Mach is positive. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach 0 is allowed and gives zero speed ratio.

**How it fits:** Use [rayleigh_density_ratio](#rayleigh_density_ratio) to compare the related sonic-reference ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_velocity_ratio_u](#rayleigh_velocity_ratio_u) takes measured numbers; [rayleigh_velocity_ratio_propagate](#rayleigh_velocity_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_velocity_ratio`.

### rayleigh_total_temperature_ratio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**More detail:** The result compares local temperature at rest with its value at the sonic reference state. The calculation combines the static temperature ratio with the heating due to bringing the gas to rest. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. The ratio peaks at Mach 1, so its inverse needs a chosen branch.

**How it fits:** Use [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) to recover the Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_total_temperature_ratio_u](#rayleigh_total_temperature_ratio_u) takes measured numbers; [rayleigh_total_temperature_ratio_propagate](#rayleigh_total_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula changes its expression at Mach 1. The value does not step there and both slopes are 0, so the standard deviation is the linear one; within 2 standard deviations of Mach 1 the result has the warning `near_limit` (a corner with step 0). There is no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_total_temperature_ratio`.

### rayleigh_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**More detail:** The result compares local pressure at rest with its value at the sonic reference state. The calculation combines the static pressure ratio with the pressure rise from bringing the gas to rest. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. The ratio has its minimum at Mach 1, so its inverse needs a chosen branch.

**How it fits:** Use [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) to recover the Mach number from this ratio.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`).
- The result is too large for the number type (`Error::NoValue`).

**Method:** Closed formula of the Mach number and gamma.

**Uncertain form:** [rayleigh_total_pressure_ratio_u](#rayleigh_total_pressure_ratio_u) takes measured numbers; [rayleigh_total_pressure_ratio_propagate](#rayleigh_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_total_pressure_ratio`.

## Rayleigh inverses

These functions give the Mach number when you know a Rayleigh result.

### rayleigh_mach_from_total_temperature_ratio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**More detail:** The result is the Mach number on the chosen heating-flow branch. The solver narrows an interval whose total-temperature ratios surround the input. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The subsonic ratio ranges from zero to one, while the supersonic ratio must exceed its infinite-speed limit.

**How it fits:** Use [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) for the forward heating calculation.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the total temperature formula with a bracketing solver.

**Uncertain form:** [rayleigh_mach_from_total_temperature_ratio_u](#rayleigh_mach_from_total_temperature_ratio_u) takes measured numbers; [rayleigh_mach_from_total_temperature_ratio_propagate](#rayleigh_mach_from_total_temperature_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 (and at ratio 0 on the subsonic branch) the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names `ratio`. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_total_temperature_ratio`.

### rayleigh_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**More detail:** The result is the Mach number that gives the supplied pressure-at-rest ratio. The solver narrows an interval on the chosen side of Mach 1. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Ratios below one have no solution, and the subsonic branch cannot exceed its value at Mach 0.

**How it fits:** Use [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) for the forward calculation and the subsonic endpoint.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`.
- The solver does not finish (`Error::NoConvergence`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.

**Uncertain form:** [rayleigh_mach_from_total_pressure_ratio_u](#rayleigh_mach_from_total_pressure_ratio_u) takes measured numbers; [rayleigh_mach_from_total_pressure_ratio_propagate](#rayleigh_mach_from_total_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 and at the subsonic maximum ratio the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_total_pressure_ratio`.

### rayleigh_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**More detail:** The result is the Mach number that gives the local pressure ratio. The calculation reverses the momentum relation and takes a square root. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. A ratio of gamma plus one gives Mach 0, and zero pressure ratio is excluded.

**How it fits:** Use [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) to calculate the pressure ratio from a known Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or at least gamma + 1 gives `Error::NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.

**Uncertain form:** [rayleigh_mach_from_pressure_ratio_u](#rayleigh_mach_from_pressure_ratio_u) takes measured numbers; [rayleigh_mach_from_pressure_ratio_propagate](#rayleigh_mach_from_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At the largest ratio (Mach 0) the slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_pressure_ratio`.

## Pipe flow with friction (Rust only)

These functions give the flow of an ideal gas through a long pipe of constant inner diameter. The friction factor `f` is the Darcy factor (4 times the Fanning factor). The loss number is `f L / D`. Units are SI: pressure in Pa, temperature in K, gas constant in J/(kg K), length and diameter in m, mass flux in kg/(m^2 s). The functions leave out height change, real gas behaviour, and entrance and fitting losses; add a loss coefficient `K` to `f L / D` by raising `friction_factor` or `length`.

### isothermal_mass_flux

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

**More detail:** The result follows from the momentum balance with Darcy friction: `G^2 = (p1^2 - p2^2) / (R T (f L / D + 2 ln(p1 / p2)))`. When the outlet pressure is below the choke pressure `p2*`, the flow stays at its maximum, `choked` is true and `outlet_pressure` is `p2*`.

**How it fits:** Use [isothermal_outlet_pressure](#isothermal_outlet_pressure) or [isothermal_inlet_pressure](#isothermal_inlet_pressure) for the reverse question, and [isothermal_choke_pressure_ratio](#isothermal_choke_pressure_ratio) for the choke limit.

**Inputs:**
- `p1`, `p2` (Pa): inlet and outlet pressure, `0 < p2 <= p1`.
- `temperature` (K): the gas temperature. `gas_constant` (J/(kg K)): the gas constant of the gas.
- `friction_factor` (no unit): the Darcy factor. `length`, `diameter` (m): the pipe length and inner diameter.

**Result:** `IsothermalFlow` with `mass_flux` (kg/(m^2 s)), `outlet_pressure` (Pa) and `choked`.

**It fails when:**
- An input is not finite and greater than 0, or `p2 > p1` (`Error::InvalidInput`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::isothermal_mass_flux;
let r = isothermal_mass_flux(5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
assert!(!r.choked && (r.mass_flux - 117.12).abs() < 0.05);
```

**Method:** Closed formula; the choke ratio by bisection.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_mass_flux`.

### isothermal_outlet_pressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

**More detail:** This is the inverse of [isothermal_mass_flux](#isothermal_mass_flux) on the branch that is not choked, found by bisection.

**How it fits:** Use it with a known flow to size a pressure drop.

**Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p1` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

**Result:** The outlet pressure `p2` (Pa).

**It fails when:**
- An input is not valid (`Error::InvalidInput`).
- The mass flux is above the maximum for this inlet pressure (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::isothermal_outlet_pressure;
let p2 = isothermal_outlet_pressure(5.0e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
assert!((p2 - 4.5e5).abs() < 500.0);
```

**Method:** Bisection.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_outlet_pressure`.

### isothermal_inlet_pressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

**More detail:** This is the inverse of [isothermal_mass_flux](#isothermal_mass_flux) for `p1`. The outlet velocity must not exceed `sqrt(R T)`.

**How it fits:** Use it to find the supply pressure that a given flow needs.

**Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p2` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

**Result:** The inlet pressure `p1` (Pa).

**It fails when:**
- An input is not valid (`Error::InvalidInput`).
- The outlet velocity would be above `sqrt(R T)` (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::isothermal_inlet_pressure;
let p1 = isothermal_inlet_pressure(4.5e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
assert!((p1 - 5.0e5).abs() < 500.0);
```

**Method:** Bisection.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_inlet_pressure`.

### isothermal_choke_pressure_ratio

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

**More detail:** It solves `N + 2 ln r = r^2 - 1` for `r = p1 / p2*`, with the loss number `N = f L / D` (Darcy `f`). The Mach number at the choke is `1 / sqrt(k)`. `N = 0` gives 1.

**How it fits:** [isothermal_mass_flux](#isothermal_mass_flux) uses it for the `choked` flag.

**Inputs:**
- `loss` (no unit): `f L / D`, finite and at least 0.

**Result:** The ratio `p1 / p2*` (no unit).

**It fails when:**
- `loss` is not finite or is negative (`Error::InvalidInput`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::isothermal_choke_pressure_ratio;
assert_eq!(isothermal_choke_pressure_ratio(0.0_f64), Ok(1.0));
let r = isothermal_choke_pressure_ratio(40.0_f64).unwrap();
assert!((r * r - 1.0 - 2.0 * r.ln() - 40.0).abs() < 1e-10);
```

**Method:** Bisection.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_choke_pressure_ratio`.

### adiabatic_mass_flux

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

**More detail:** It finds the inlet Mach number `M1` so that the Fanno line with `f L / D` (Darcy `f`) ends at `p2`, then `G = p1 M1 sqrt(k / (R T1))`. When `p2` is at or below the pressure where `M2 = 1`, the flow is choked. Only the subsonic branch is solved.

**How it fits:** It uses the Fanno functions [fanno_friction_parameter](#fanno_friction_parameter) and [fanno_pressure_ratio](#fanno_pressure_ratio).

**Inputs:**
- `gamma` (no unit): the heat capacity ratio `k`, greater than 1.
- `p1`, `p2` (Pa), `t1` (K): the inlet static pressure, the outlet pressure and the inlet static temperature.
- `gas_constant` (J/(kg K)), `loss` (no unit): `f L / D` with the Darcy factor `f`; add the loss coefficient `K` of fittings to it.

**Result:** `AdiabaticFlow` with `mass_flux`, `mach1`, `mach2`, `temperature2` (K), `outlet_pressure` and `choked`.

**It fails when:**
- An input is not valid, or `p2 > p1` (`Error::InvalidInput`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::adiabatic_mass_flux;
let r = adiabatic_mass_flux(1.4_f64, 3.0e5, 300.0, 2.5e5, 287.05, 0.02 * 20.0 / 0.025).unwrap();
assert!(!r.choked && r.mach1 < r.mach2 && r.mach2 < 1.0);
```

**Method:** Bisection on `M1` with the Fanno functions of the crate.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/pipe_flow.md#adiabatic_mass_flux`. Gap: uses the Fanno relations, for which no source was read.

### volumetric_flow_at_reference

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

**More detail:** Ideal gas: `Q = m R T_ref / p_ref`. Use it to give a pipe flow as a standard or normal volume flow.

**How it fits:** Multiply a mass flux by the pipe area to get the mass flow, then use this function.

**Inputs:**
- `mass_flow` (kg/s, at least 0), `gas_constant` (J/(kg K)), `reference_pressure` (Pa), `reference_temperature` (K).

**Result:** The volume flow in m^3/s.

**It fails when:**
- An input is not valid (`Error::InvalidInput`).

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::volumetric_flow_at_reference;
let q = volumetric_flow_at_reference(1.0_f64, 287.05, 101_325.0, 273.15).unwrap();
assert!((q - 0.7738).abs() < 1e-3);
```

**Method:** Closed formula.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#volumetric_flow_at_reference`.

## Gas pipeline formulas and compression (Rust modules `pipeline` and `compression`)

These functions are public through their named Rust modules. Each pipeline formula is empirical, made for natural gas in the turbulent range, and its constants are rounded unit conversions of formulas in US units. Formulas: Weymouth, Panhandle A, Panhandle B, Spitzglass (high pressure), Oliphant, Fritzsche, Muller, IGT. `E` (`efficiency`) multiplies the flow. Units are SI.

### pipeline_flow

**In plain words:** Gives the gas flow in a long pipeline from the named formula (Weymouth, Panhandle A and B, Spitzglass high pressure, Oliphant, Fritzsche, Muller or IGT).

**Inputs:** `formula`, and a `PipelineInput` (`PipelineInput::new` sets `t_std` = 288.7 K, `p_std` = 101325 Pa, `z_avg` = 1, `efficiency` = 1, `viscosity` = 1e-5 Pa s): `sg`, `t_avg` (K), `length` (m), `diameter` (m), `p1`, `p2` (Pa, absolute).

**Result:** The volume flow in m^3/s at the standard state.

**It fails when:** An input is not finite or not above 0 (`Error::InvalidInput`, with the name of the input), `p2 >= p1` (name `p2`), or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let q = pipeline_flow(PipelineFormula::Weymouth, &i).unwrap();
assert!((q - 34.867).abs() < 1e-3);
```

**Method:** Empirical formula for natural gas in the turbulent range; the constants are rounded unit conversions of formulas in US units.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: published. Method: `docs/methods/pipeline.md#pipeline_flow`. see-also: P. M. Coelho, Considerations about equations for steady state flow in natural gas pipelines (2007); locator missing; read: nobody read it; the work is named only. Gap: empirical formulas; the paper cited by the fluids page was not read.

### pipeline_flow_all

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

**Inputs:** A `PipelineInput` and `out: &mut [T; 8]`.

**Result:** `out` holds the eight flows in m^3/s.

**It fails when:** An input is not finite or not above 0 (`Error::InvalidInput`, with the name of the input), `p2 >= p1` (name `p2`), or the result is not finite (`Error::NoValue`). `out` is not changed on an error.

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let mut out = [0.0; 8];
pipeline_flow_all(&i, &mut out).unwrap();
assert!(out.iter().all(|q| *q > 20.0 && *q < 70.0));
```

**Method:** Empirical formula for natural gas in the turbulent range; the constants are rounded unit conversions of formulas in US units.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Same method as `pipeline_flow`. Gap: same as `pipeline_flow`, which has no source that was read.

### pipeline_inlet_pressure

**In plain words:** Gives the inlet pressure that carries a given flow with a given outlet pressure.

**Inputs:** `formula`, a `PipelineInput` (the field `p1` is not used) and the flow `q` in m^3/s at the standard state.

**Result:** The inlet pressure in Pa.

**It fails when:** An input or `q` is not valid (`Error::InvalidInput`) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let q = pipeline_flow(PipelineFormula::Igt, &i).unwrap();
let p1 = pipeline_inlet_pressure(PipelineFormula::Igt, &i, q).unwrap();
assert!((p1 - 9.0e6).abs() < 1e-3);
```

**Method:** Closed form: solve the formula for `p1^2 - p2^2`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_inlet_pressure`.

### pipeline_outlet_pressure

**In plain words:** Gives the outlet pressure that results from a given flow and inlet pressure.

**Inputs:** `formula`, a `PipelineInput` (the field `p2` is not used) and `q` in m^3/s.

**Result:** The outlet pressure in Pa.

**It fails when:** An input is not valid (`Error::InvalidInput`); `q` is above the flow at zero outlet pressure (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let q = pipeline_flow(PipelineFormula::Weymouth, &i).unwrap();
let p2 = pipeline_outlet_pressure(PipelineFormula::Weymouth, &i, q).unwrap();
assert!((p2 - 2.0e6).abs() < 1e-3);
```

**Method:** Closed form.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_outlet_pressure`.

### pipeline_length

**In plain words:** Gives the pipe length that carries a given flow between two pressures.

**Inputs:** `formula`, a `PipelineInput` (the field `length` is not used) and `q`.

**Result:** The length in m.

**It fails when:** An input is not valid (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let q = pipeline_flow(PipelineFormula::PanhandleA, &i).unwrap();
let l = pipeline_length(PipelineFormula::PanhandleA, &i, q).unwrap();
assert!((l - 160_000.0).abs() < 1e-6);
```

**Method:** Closed form.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_length`.

### pipeline_diameter

**In plain words:** Gives the inner diameter that carries a given flow between two pressures.

**Inputs:** `formula`, a `PipelineInput` (the field `diameter` is not used) and `q`.

**Result:** The diameter in m.

**It fails when:** An input is not valid (`Error::InvalidInput`); no diameter from 1e-4 m to 1e3 m gives `q` for Spitzglass or Oliphant (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let q = pipeline_flow(PipelineFormula::Oliphant, &i).unwrap();
let d = pipeline_diameter(PipelineFormula::Oliphant, &i, q).unwrap();
assert!((d - 0.34).abs() < 1e-9);
```

**Method:** Closed form, except Spitzglass and Oliphant: bisection of `ln D`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_diameter`.

### pipeline_flow_u

**In plain words:** Gives the flow with its standard deviation from the standard deviations of the inputs.

**Inputs:** `formula`, a `PipelineInput` and a `PipelineStdDev` (`PipelineStdDev::exact()` has all zeros).

**Result:** `Uncertain` with the flow and its standard deviation.

**It fails when:** As `pipeline_flow`, or a standard deviation is negative or not finite (`UncertainError`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let mut sd = PipelineStdDev::exact();
sd.diameter = 0.0034;
let r = pipeline_flow_u(PipelineFormula::Weymouth, &i, &sd).unwrap();
assert!(r.std_dev > 0.0 && r.std_dev < r.value);
```

**Method:** First order: the relative variance is the sum of (exponent times relative standard deviation)^2; for `p1` and `p2` the slope is `n Q 2 p / (p1^2 - p2^2)`.

**Sources:** Same method as `pipeline_flow`. Gap: empirical formulas; the paper cited by the fluids page was not read.

### pipeline_flow_propagate

**In plain words:** Gives the flow, its standard deviation and the full gradient, with an optional correlation matrix, for the 11 inputs in the order `sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std`.

**Inputs:** `formula`, a `PipelineInput`, `[T; 11]` standard deviations, `Option<&[[T; 11]; 11]>`.

**Result:** `Propagated<T, 11>`.

**It fails when:** As `pipeline_flow_u`, or the matrix is not valid (`UncertainError::BadCorrelation`).

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let mut sd = [0.0; 11];
sd[3] = 0.001;
let p = pipeline_flow_propagate(PipelineFormula::Weymouth, &i, sd, None).unwrap();
assert!(p.output.std_dev > 0.0);
```

**Method:** As `pipeline_flow_u`.

**Sources:** Same method as `pipeline_flow`. Gap: empirical formulas; the paper cited by the fluids page was not read.

### pipeline_flow_budget

**In plain words:** Tells which input drives the uncertainty of the flow: the share of each input in the variance.

**Inputs:** `formula`, a `PipelineInput` and a `PipelineStdDev`.

**Result:** `[T; 11]` shares that add to 1 (all 0 when every standard deviation is 0).

**It fails when:** As `pipeline_flow_propagate`.

**Example:**

```rust
use ricemath_fluid_compressible::pipeline::*;
let i = PipelineInput::new(0.693_f64, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
let mut sd = PipelineStdDev::exact();
sd.diameter = 0.0034;
let b = pipeline_flow_budget(PipelineFormula::Weymouth, &i, &sd).unwrap();
assert!((b[3] - 1.0).abs() < 1e-12);
```

**Method:** Share = (gradient times standard deviation)^2 over the sum.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_flow_budget`.

### isothermal_work_compression

**In plain words:** Gives the work to compress a gas at constant temperature.

**Inputs:** `p1`, `p2` (Pa), `t` (K), `z`, all above 0.

**Result:** Work in J/mol.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let w = isothermal_work_compression(1e5_f64, 1e6, 300.0, 1.0).unwrap();
assert!((w - 5743.427304244769).abs() < 1e-8);
```

**Method:** `Z R T ln(P2/P1)`, `R` = 8.31446261815324 J/(mol K).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#isothermal_work_compression`.

### isentropic_work_compression

**In plain words:** Gives the work to compress a gas along an isentrope, with the compressor efficiency.

**Inputs:** `t1` (K), `k` above 1, `p1`, `p2` (Pa), `z`, `eta` in (0, 1].

**Result:** Work in J/mol.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let w = isentropic_work_compression(300.0_f64, 1.4, 1e5, 1e6, 1.0, 0.78).unwrap();
assert!((w - 10416.876986384483).abs() < 1e-7);
```

**Method:** `(k/(k-1)) Z R T1 [(P2/P1)^((k-1)/k) - 1]/eta`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_work_compression`.

### isentropic_t_rise_compression

**In plain words:** Gives the outlet temperature of a compressor.

**Inputs:** `t1` (K), `p1`, `p2` (Pa), `k` above 1, `eta` in (0, 1].

**Result:** Outlet temperature in K.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let t = isentropic_t_rise_compression(286.8_f64, 54050.0, 432400.0, 1.4, 1.0).unwrap();
assert!((t - 519.5230938217769).abs() < 1e-9);
```

**Method:** `T1 + T1 [(P2/P1)^((k-1)/k) - 1]/eta`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_t_rise_compression`.

### polytropic_exponent

**In plain words:** Gives the polytropic exponent from the polytropic efficiency.

**Inputs:** `k` above 1, `eta_p` in (0, 1].

**Result:** The exponent `n`.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`). `1 - k (1 - eta_p) <= 0` gives `Error::NoValue`.

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let n = polytropic_exponent(1.4_f64, 0.78).unwrap();
assert!((n - 1.5780346820809246).abs() < 1e-14);
```

**Method:** `n = k eta_p / (1 - k (1 - eta_p))`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#polytropic_exponent`.

### polytropic_efficiency_from_exponent

**In plain words:** Gives the polytropic efficiency from the exponent (inverse of `polytropic_exponent`).

**Inputs:** `k` above 1, `n` above 1.

**Result:** `eta_p` in (0, 1].

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`). An efficiency outside (0, 1] gives `Error::NoValue`.

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let e = polytropic_efficiency_from_exponent(1.4_f64, 1.5780346820809246).unwrap();
assert!((e - 0.78).abs() < 1e-14);
```

**Method:** `eta_p = n (k - 1) / (k (n - 1))`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#polytropic_efficiency_from_exponent`.

### isentropic_efficiency_from_polytropic

**In plain words:** Gives the isentropic efficiency of a compressor from its polytropic efficiency.

**Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_p` in (0, 1].

**Result:** `eta_s`.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let e = isentropic_efficiency_from_polytropic(10.0_f64, 1.4, 0.78).unwrap();
assert!((e - 0.7027614191263859).abs() < 1e-14);
```

**Method:** `[PR^((k-1)/k) - 1] / [PR^((k-1)/(k eta_p)) - 1]` (derived for this library, not read in a source).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_efficiency_from_polytropic`.

### polytropic_efficiency_from_isentropic

**In plain words:** Gives the polytropic efficiency from the isentropic efficiency.

**Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_s` in (0, 1].

**Result:** `eta_p`.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let s = isentropic_efficiency_from_polytropic(10.0_f64, 1.4, 0.78).unwrap();
let p = polytropic_efficiency_from_isentropic(10.0_f64, 1.4, s).unwrap();
assert!((p - 0.78).abs() < 1e-12);
```

**Method:** Bisection of `eta_p` on (0, 1].

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/compression.md#polytropic_efficiency_from_isentropic`. Gap: no source read for the method; numeric solution or derivation not written.

### compression_power

**In plain words:** Gives the compressor power from the work per mole and the molar flow.

**Inputs:** `work_per_mol` (J/mol), `molar_flow` (mol/s), both above 0.

**Result:** Power in W.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
assert_eq!(compression_power(1000.0_f64, 2.0), Ok(2000.0));
```

**Method:** Product.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/compression.md#compression_power`.

### compression_power_mass

**In plain words:** Gives the compressor power from the work per mole, the molar mass and the mass flow.

**Inputs:** `work_per_mol` (J/mol), `molar_mass` (kg/mol), `mass_flow` (kg/s), all above 0.

**Result:** Power in W.

**It fails when:** An input is not valid (`Error::InvalidInput`, with the name of the input) or the result is not finite (`Error::NoValue`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
assert_eq!(compression_power_mass(1000.0_f64, 0.5, 2.0), Ok(4000.0));
```

**Method:** `work * mass_flow / molar_mass`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/compression.md#compression_power_mass`.

### isothermal_work_compression_u

**In plain words:** Gives the isothermal work with its standard deviation.

**Inputs:** Values `[p1, p2, t, z]` and standard deviations (also `_propagate` with a correlation matrix and the gradient).

**Result:** `Uncertain` work in J/mol.

**It fails when:** As `isothermal_work_compression`, or a standard deviation is not valid (`UncertainError`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let r = isothermal_work_compression_u([1e5_f64, 1e6, 300.0, 1.0], [0.0, 0.0, 3.0, 0.0]).unwrap();
assert!((r.std_dev / r.value - 0.01).abs() < 1e-12);
```

**Method:** First order, exact derivatives.

**Sources:** Same method as `isothermal_work_compression`.

### isentropic_work_compression_u

**In plain words:** Gives the isentropic work with its standard deviation.

**Inputs:** Values `[t1, k, p1, p2, z, eta]` and standard deviations (also `_propagate`).

**Result:** `Uncertain` work in J/mol.

**It fails when:** As `isentropic_work_compression`, or a standard deviation is not valid (`UncertainError`).

**Example:**

```rust
use ricemath_fluid_compressible::compression::*;
let r = isentropic_work_compression_u([300.0_f64, 1.4, 1e5, 1e6, 1.0, 0.78], [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
assert!(r.std_dev > 0.0);
```

**Method:** First order, exact derivatives.

**Sources:** Same method as `isentropic_work_compression`.

## Further flow models (Rust module APIs)

These functions are public through their named Rust modules.
The vibration model allows heat storage to change with temperature.

### shock_polar_velocity

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

**More detail:** The two results locate a point on a plot of possible downstream velocities, called a shock polar. The calculation uses compression to find the speed lost across the front. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The wave angle must be at least the Mach angle.

**How it fits:** Use [shock_polar_pressure](#shock_polar_pressure) to describe the same shock by its pressure and turn.

**Inputs:** Finite `gamma > 1`, finite `mach >= 1`, and wave angle `beta` in radians from the Mach angle to `pi/2`.

**Result:** `(u, v)`, downstream velocity divided by upstream speed, along and across the original flow.

**It fails when:** An input is outside its domain (`Error::InvalidInput`), the angle is below the Mach angle or a result is nonfinite (`Error::NoValue`).

**Method:** Oblique-shock relations and the density jump.

**Uncertain form:** [shock_polar_velocity_u](#shock_polar_velocity_u) takes measured numbers; [shock_polar_velocity_propagate](#shock_polar_velocity_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/shock_polar.md#shock_polar_velocity`.

### shock_polar_pressure

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

**More detail:** The results locate a point on a plot of pressure against turning angle, called a shock polar. The calculation applies the pressure jump to the speed crossing the slanted front. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. All wave angles must remain between the Mach angle and a right angle.

**How it fits:** Use [shock_polar_velocity](#shock_polar_velocity) to plot the same shock in terms of velocity.

**Inputs:** Finite `gamma > 1`, finite `mach >= 1`, and wave angle `beta` in radians from the Mach angle to `pi/2`.

**Result:** A pair: deflection in radians and static pressure ratio `p2/p1`.

**It fails when:** An input is outside its domain (`Error::InvalidInput`), the angle is below the Mach angle or a result is nonfinite (`Error::NoValue`).

**Method:** Oblique-shock deflection and normal-shock pressure from the normal Mach component.

**Uncertain form:** [shock_polar_pressure_u](#shock_polar_pressure_u) takes measured numbers; [shock_polar_pressure_propagate](#shock_polar_pressure_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/shock_polar.md#shock_polar_pressure`.

### oblique_shock_regular_reflection

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

**More detail:** The returned state describes two shocks that return the gas to a direction parallel to the wall. The calculation finds the first turn, then asks a second shock to undo it. The [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. It excludes subsonic intermediate flow and does not model a reflection with a third shock front, called Mach reflection.

**How it fits:** This call uses [oblique_shock_wave_angle](#oblique_shock_wave_angle) to find the reflected shock angle.

**Inputs:** Finite `gamma > 1`, finite `mach >= 1`, incident wave angle `incident_beta` in radians, and `ShockBranch` for the reflected shock.

**Result:** A `RegularReflection` with turning angle, intermediate Mach number, reflected wave and wall angles, downstream Mach number, and pressure ratio `p3/p1`.

**It fails when:** An input is invalid (`Error::InvalidInput`), no attached two-shock state exists or a result is nonfinite (`Error::NoValue`), or the wave-angle solver fails (`Error::NoConvergence`).

**Method:** Two consecutive oblique shocks with equal and opposite flow turns.

**Uncertain form:** [oblique_shock_regular_reflection_u](#oblique_shock_regular_reflection_u) takes measured numbers; [oblique_shock_regular_reflection_propagate](#oblique_shock_regular_reflection_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The reflected wave angle is the implicit derivative of the deflection equation. At the largest attached turn of the second shock the slope is infinite and the outputs that depend on it are unavailable with a reason; the other outputs stay. The result has the warning `near_limit` naming `mach` when the Mach number between the shocks comes within 2 standard deviations of 1. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/reflection.md#oblique_shock_regular_reflection`.

### end_wall_reflected_shock_pressure_ratio

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

**More detail:** The result compares the final end-wall pressure with pressure just behind the incident shock. The calculation substitutes the incident pressure rise into the reflected-shock formula. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. An incident Mach number of one gives a ratio of one.

**How it fits:** Use [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) for the incident pressure rise that feeds this calculation.

**Inputs:** Finite `gamma > 1` and finite `incident_mach >= 1`, measured relative to the gas at rest ahead of the incident shock.

**Result:** Pressure ratio `p5/p2` across the reflected shock, with no unit.

**It fails when:** An input is invalid (`Error::InvalidInput`) or a result is nonfinite (`Error::NoValue`).

**Method:** Closed reflected-shock pressure relation from the incident pressure ratio.

**Uncertain form:** [end_wall_reflected_shock_pressure_ratio_u](#end_wall_reflected_shock_pressure_ratio_u) takes measured numbers; [end_wall_reflected_shock_pressure_ratio_propagate](#end_wall_reflected_shock_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: textbook. Method: `docs/methods/reflection.md#end_wall_reflected_shock_pressure_ratio`. Gap: derivation of the reflected-shock relation not written; no source read.

### conical_shock_flow_taylor_maccoll

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

**More detail:** The result describes the cone surface where the gas stops moving toward the cone axis. The calculation follows changes in velocity from the shock toward the axis, a process called integration. The [fourth-order Runge-Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) supplies the method. It uses 4000 steps for f64 or 500 for f32, and accuracy falls for very thin cones.

**How it fits:** Use [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) when the cone half angle is known instead of the wave angle.

**Inputs:** Finite `gamma > 1` and finite `mach >= 1`, with angles in radians. `beta` lies from the Mach angle to `pi/2`.

**Result:** `ConeFlow`: cone half angle, surface Mach number and surface-to-upstream static pressure ratio.

**It fails when:** An input is invalid (`Error::InvalidInput`), the wave angle is below the Mach angle, no cone surface is found or a result is nonfinite (`Error::NoValue`).

**Method:** Taylor-Maccoll equations integrated with fixed-step fourth-order Runge-Kutta.

**Uncertain form:** [conical_shock_flow_taylor_maccoll_u](#conical_shock_flow_taylor_maccoll_u) takes measured numbers; [conical_shock_flow_taylor_maccoll_propagate](#conical_shock_flow_taylor_maccoll_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The surface of the cone is a root of the velocity component Vt, so the slope is the implicit derivative. Each output has its own standard deviation; an output whose slope is not finite is unavailable with a reason, and the others stay. There is no corner and no jump.

**Sources:** Kind: published. Method: `docs/methods/conical.md#conical_shock_flow_taylor_maccoll`. formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only. Gap: the Taylor-Maccoll paper was not read; steps not written.

### conical_shock_max_cone_angle_taylor_maccoll

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

**More detail:** The result is the largest cone half angle found among attached shock solutions. The search repeatedly removes the part of a wave-angle interval that cannot contain the peak. The [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) supplies the method. It runs 40 search steps and inherits the loss of accuracy for very thin cones.

**How it fits:** This search repeatedly evaluates [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) to locate the peak.

**Inputs:** Finite `gamma > 1` and finite `mach >= 1`, with angles in radians.

**Result:** Maximum cone half angle in radians.

**It fails when:** An input is invalid (`Error::InvalidInput`), no attached cone is found, including at Mach 1, or a result is nonfinite (`Error::NoValue`).

**Method:** Golden-section search over Taylor-Maccoll cone solutions.

**Uncertain form:** [conical_shock_max_cone_angle_taylor_maccoll_u](#conical_shock_max_cone_angle_taylor_maccoll_u) takes measured numbers; [conical_shock_max_cone_angle_taylor_maccoll_propagate](#conical_shock_max_cone_angle_taylor_maccoll_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the partial derivative at the wave angle of the largest cone. The search for the peak is not a seam. There is no corner and no jump.

**Sources:** Kind: published. Method: `docs/methods/conical.md#conical_shock_max_cone_angle_taylor_maccoll`. formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only. Gap: the Taylor-Maccoll paper was not read; steps not written.

### conical_shock_wave_angle_taylor_maccoll

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

**More detail:** The result is the weak or strong shock angle that fits the cone surface. The search halves an interval of wave angles and tests which side gives the required cone angle. The [bisection method](https://en.wikipedia.org/wiki/Bisection_method) supplies the method. The cone angle must be positive and no greater than the computed attached maximum.

**How it fits:** Call [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) to check the attached-cone limit.

**Inputs:** Finite `gamma > 1` and finite `mach >= 1`, with angles in radians. Positive finite `cone_angle` no greater than the attached maximum; `ShockBranch::Weak` or `ShockBranch::Strong`.

**Result:** Wave angle in radians on the chosen branch.

**It fails when:** An input is invalid (`Error::InvalidInput`), the cone angle exceeds the attached maximum or a result is nonfinite (`Error::NoValue`).

**Method:** Taylor-Maccoll cone solutions with branch selection and bisection.

**Uncertain form:** [conical_shock_wave_angle_taylor_maccoll_u](#conical_shock_wave_angle_taylor_maccoll_u) takes measured numbers; [conical_shock_wave_angle_taylor_maccoll_propagate](#conical_shock_wave_angle_taylor_maccoll_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that is solved. At the largest attached cone the slope is infinite and the output is unavailable. There is no corner and no jump.

**Sources:** Kind: published. Method: `docs/methods/conical.md#conical_shock_wave_angle_taylor_maccoll`. formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only. Gap: the Taylor-Maccoll paper was not read; steps not written.

### vibrational_gamma

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

**More detail:** The result is the local ratio of heat capacities after molecular vibration starts storing energy. The model treats one way for a molecule to vibrate as a spring-like motion. The [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies the method. It excludes molecules breaking apart, becoming charged, and effects of dense gases.

**How it fits:** Use [vibrational_isentropic_mach](#vibrational_isentropic_mach) to calculate flow speed with this temperature-dependent heat storage.

**Inputs:** Finite `gamma > 1` for the gas without vibration and positive finite vibration temperature `theta_v`; all temperatures are absolute and use the same unit. Positive finite `temperature`.

**Result:** Local ratio of specific heats, with no unit.

**It fails when:** An input is invalid (`Error::InvalidInput`) or the result is nonfinite (`Error::NoValue`).

**Method:** Specific heat of one equilibrium harmonic-oscillator vibration mode.

**Uncertain form:** [vibrational_gamma_u](#vibrational_gamma_u) takes measured numbers; [vibrational_gamma_propagate](#vibrational_gamma_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_gamma`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (180) with Eq. (178), p. 627 (PDF p. 16); read: the author of the register read it.

### vibrational_isentropic_mach

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

**More detail:** The result is the flow speed divided by the sound speed at the local temperature. The calculation turns the drop in stored thermal energy, called enthalpy, into motion. The [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies the method. The static temperature cannot exceed the temperature at rest.

**How it fits:** Use [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) for the pressure ratio of the same two temperatures.

**Inputs:** Finite `gamma > 1` for the gas without vibration and positive finite vibration temperature `theta_v`; all temperatures are absolute and use the same unit. Positive finite `temperature <= total_temperature`.

**Result:** Mach number, with no unit.

**It fails when:** An input is invalid, including a static temperature above the total temperature (`Error::InvalidInput`), or the result is nonfinite (`Error::NoValue`).

**Method:** Energy balance with temperature-dependent enthalpy and sound speed.

**Uncertain form:** [vibrational_isentropic_mach_u](#vibrational_isentropic_mach_u) takes measured numbers; [vibrational_isentropic_mach_propagate](#vibrational_isentropic_mach_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At equal temperatures the Mach number is 0 and its slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_isentropic_mach`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (186), p. 628 (PDF p. 17); read: the author of the register read it.

### vibrational_isentropic_pressure_ratio

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

**More detail:** The result compares pressure at rest with local pressure for the vibrating gas. The calculation balances entropy, a measure of how thermal energy is spread, between the two temperatures. The [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies the method. Equal temperatures give a ratio of one, and the static temperature cannot exceed the total temperature.

**How it fits:** Use [vibrational_isentropic_mach](#vibrational_isentropic_mach) for the Mach number of the same two states.

**Inputs:** Finite `gamma > 1` for the gas without vibration and positive finite vibration temperature `theta_v`; all temperatures are absolute and use the same unit. Positive finite `temperature <= total_temperature`.

**Result:** Stagnation-to-static pressure ratio `p0/p`, with no unit.

**It fails when:** An input is invalid (`Error::InvalidInput`) or the result is nonfinite (`Error::NoValue`).

**Method:** Exponential of the temperature-dependent entropy difference.

**Uncertain form:** [vibrational_isentropic_pressure_ratio_u](#vibrational_isentropic_pressure_ratio_u) takes measured numbers; [vibrational_isentropic_pressure_ratio_propagate](#vibrational_isentropic_pressure_ratio_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_isentropic_pressure_ratio`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (189), p. 628 (PDF p. 17); read: the author of the register read it.

### vibrational_normal_shock

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

**More detail:** The result gives all three state jumps with vibration in equilibrium on both sides of the shock. The solver halves an interval of downstream-to-upstream speed ratios until the energy balance is satisfied to the iteration limit. The [bisection method](https://en.wikipedia.org/wiki/Bisection_method) supplies the method. Accuracy falls between Mach 1 and about 1.01, where the shock jump is small.

**How it fits:** Use [vibrational_gamma](#vibrational_gamma) to inspect the local heat-capacity ratio on either side.

**Inputs:** Finite `gamma > 1` for the gas without vibration and positive finite vibration temperature `theta_v`; all temperatures are absolute and use the same unit. Finite upstream `mach >= 1` and positive finite upstream `temperature`.

**Result:** `VibrationalShock` with downstream-to-upstream pressure, density and temperature ratios.

**It fails when:** An input is invalid (`Error::InvalidInput`) or a result is nonfinite (`Error::NoValue`).

**Method:** Bisection of the energy balance with mass and momentum conservation.

**Uncertain form:** [vibrational_normal_shock_u](#vibrational_normal_shock_u) takes measured numbers; [vibrational_normal_shock_propagate](#vibrational_normal_shock_propagate) takes arrays and a correlation matrix. The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the energy equation. At Mach 1 the slope is the physical right derivative. There is no corner and no jump.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_normal_shock`. see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eqs. (84), (85), p. 618 and Eq. (193), p. 629 (PDF p. 7, 18); read: the author of the register read it.

## Nozzle flow (Rust module `nozzle`)

The functions of this section are in the module `ricemath_fluid_compressible::nozzle` and are not re-exported at the crate root. The gas is perfect with ratio of specific heats `k` and gas constant `r` in J/(kg K); `p0` and `t0` are the stagnation pressure and temperature. They give the perfect-gas nozzle relations only; for rocket performance from the chemistry of the gas use the crate ricemath-combustion. Tolerance against independent reference values: 1e-11 relative.

### mass_flow_parameter

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

**More detail:** `sqrt(k) M (1 + (k - 1)/2 M^2)^(-(k + 1)/(2 (k - 1)))`, the value of mdot sqrt(R T0)/(A p0).

**Inputs:**
- `mach` (no unit): finite and at least 0.
- `k` (no unit): ratio of specific heats, finite and greater than 1.

**Result:** The dimensionless mass flow (no unit).

**It fails when:**
- `k` or `mach` is outside its range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::mass_flow_parameter(1.0, 1.4)` gives 0.6847314563772704 (the choked value).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#mass_flow_parameter`.

### choked_flow_parameter

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

**More detail:** `sqrt(k) (2/(k + 1))^((k + 1)/(2 (k - 1)))`.

**Inputs:**
- `k` (no unit): finite and greater than 1.

**Result:** The dimensionless choked mass flow (no unit).

**It fails when:**
- `k` is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::choked_flow_parameter(1.4)` gives 0.6847314563772704.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#choked_flow_parameter`.

### mass_flow

**In plain words:** Gives the mass flow through an area at a Mach number.

**More detail:** `A p0 mass_flow_parameter(M, k) / sqrt(R T0)`.

**Inputs:**
- `area` (m^2), `p0` (Pa), `t0` (K): greater than 0.
- `mach` (no unit): at least 0.
- `k` (no unit): greater than 1; `r` (J/(kg K)): greater than 0.

**Result:** The mass flow in kg/s.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`, named by the argument).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::mass_flow(0.001, 1.0, 1e6, 300.0, 1.4, 287.05)` gives 2.333355315510635 kg/s.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#mass_flow`.

### choked_mass_flow

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

**More detail:** The mass flow at Mach 1.

**Inputs:**
- `throat_area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The mass flow in kg/s.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::choked_mass_flow(0.001, 1e6, 300.0, 1.4, 287.05)` gives 2.333355315510635 kg/s.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#choked_mass_flow`.

### throat_area_for_mass_flow

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

**More detail:** `mdot sqrt(R T0) / (p0 choked_flow_parameter(k))`.

**Inputs:**
- `mdot` (kg/s), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The throat area in m^2.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::throat_area_for_mass_flow(2.333355315510635, 1e6, 300.0, 1.4, 287.05)` gives 0.001 m^2.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#throat_area_for_mass_flow`.

### critical_pressure_ratio

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

**More detail:** `(2/(k + 1))^(k/(k - 1))`.

**Inputs:**
- `k` (no unit): greater than 1.

**Result:** The critical ratio p*/p0 (no unit).

**It fails when:**
- `k` is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::critical_pressure_ratio(1.4)` gives 0.5282817877171742.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#critical_pressure_ratio`.

### discharge_mass_flow

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

**More detail:** Choked when back_pressure/p0 is at most the critical ratio; else the exit Mach number comes from the pressure ratio. The result is multiplied by the discharge coefficient. The crate gives no table of coefficients.

**Inputs:**
- `area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `back_pressure` (Pa): greater than 0 and at most `p0`.
- `k` (no unit): greater than 1; `discharge_coefficient`: greater than 0 (1 for the ideal nozzle).

**Result:** The pair (mass flow in kg/s, choked).

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::discharge_mass_flow(0.001, 1e6, 300.0, 0.8e6, 1.4, 287.05, 1.0)` gives (1.910561223890074, false).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/nozzle.md#discharge_mass_flow`. Gap: no source read for the method; numeric solution or derivation not written.

### nozzle_pressure_ratios

**In plain words:** Gives the three exit pressure ratios p/p0 that mark the regimes of a convergent-divergent nozzle.

**More detail:** r1 is the subsonic solution of the area relation, r3 the supersonic solution (design point) and r2 the back pressure for a normal shock in the exit plane.

**Inputs:**
- `area_ratio` (no unit): exit area over throat area, at least 1.
- `k` (no unit): greater than 1.

**Result:** The triple (r1, r2, r3) (no unit).

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The inverse area relation gives no value (`Error::NoValue`).

**Example:** `nozzle::nozzle_pressure_ratios(2.0, 1.4)` gives (0.93716..., 0.51340..., 0.09393...).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_pressure_ratios`. Gap: no source read for the method; numeric solution or derivation not written.

### nozzle_regime

**In plain words:** Tells how a convergent-divergent nozzle runs at a given back pressure: subsonic, shock inside, overexpanded, design or underexpanded.

**More detail:** The back pressure ratio is compared with r1, r2 and r3 of `nozzle_pressure_ratios`; equal to r3 within 1e-9 relative is the design case. The result type is `NozzleRegime`.

**Inputs:**
- `area_ratio` (no unit): at least 1.
- `back_pressure_ratio` (no unit): greater than 0 and at most 1.
- `k` (no unit): greater than 1.

**Result:** A `NozzleRegime` value.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::nozzle_regime(2.0, 0.7, 1.4)` gives `NozzleRegime::ShockInside`.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_regime`. Gap: no source read for the method; numeric solution or derivation not written.

### nozzle_shock_location

**In plain words:** Finds the normal shock inside the divergent part of a choked nozzle.

**More detail:** The exit Mach number is the subsonic root of the mass-flow balance at the back pressure; the total pressure ratio across the shock follows from it; the shock Mach number is the inverse of the normal-shock total pressure ratio.

**Inputs:**
- `area_ratio` (no unit): at least 1.
- `back_pressure_ratio` (no unit): greater than 0 and at most 1; the regime must be `ShockInside`.
- `k` (no unit): greater than 1.

**Result:** The tuple (shock Mach number, shock area ratio A/A*, exit Mach number, total pressure ratio across the shock).

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The regime is not `ShockInside` (`Error::NoValue`).

**Example:** `nozzle::nozzle_shock_location(2.0, 0.7, 1.4)` gives (1.8627125267658449, 1.5100946975161598, 0.40668808709386084, 0.7844503589976806).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_shock_location`. Gap: no source read for the method; numeric solution or derivation not written.

### thrust_coefficient

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

**More detail:** Momentum term plus pressure term. Valid for the design and underexpanded regimes, and for the overexpanded regime without flow separation (not checked).

**Inputs:**
- `area_ratio` (no unit): at least 1.
- `ambient_pressure_ratio` (no unit): pa/p0, at least 0 (0 is vacuum).
- `k` (no unit): greater than 1.

**Result:** The thrust coefficient (no unit).

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::thrust_coefficient(2.0, 0.0, 1.4)` gives 1.4576000969485472.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: algorithm. Method: `docs/methods/nozzle.md#thrust_coefficient`. Gap: no source read for the method; numeric solution or derivation not written.

### thrust

**In plain words:** Gives the thrust from the thrust coefficient.

**More detail:** `C_F p0 A*`.

**Inputs:**
- `throat_area` (m^2) and `p0` (Pa): greater than 0.
- `coefficient` (no unit): finite.

**Result:** The thrust in N.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).
- The result is not finite (`Error::NoValue`).

**Example:** `nozzle::thrust(0.001, 1e6, 1.5)` gives 1500.0 N.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/nozzle.md#thrust`.

### characteristic_velocity

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

**More detail:** `sqrt(R T0) / choked_flow_parameter(k)`. The functions of this section give the perfect-gas nozzle relations only; the crate ricemath-combustion gives rocket performance from the chemistry of the gas.

**Inputs:**
- `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The characteristic velocity in m/s.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::characteristic_velocity(3000.0, 1.2, 400.0)` gives 1689.1171380665114 m/s.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: derived. Derivation or definition: `docs/methods/nozzle.md#characteristic_velocity`.

### specific_impulse

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

**More detail:** `C_F c* / g0` with g0 = 9.80665 m/s^2 (exact by definition).

**Inputs:**
- `thrust_coefficient` (no unit): finite.
- `characteristic_velocity` (m/s): greater than 0.

**Result:** The specific impulse in seconds.

**It fails when:**
- An input is outside its range (`Error::InvalidInput`).

**Example:** `nozzle::specific_impulse(1.5, 1500.0)` gives 229.4 s (1.5 * 1500 / 9.80665).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/nozzle.md#specific_impulse`.

### choked_mass_flow_u

**In plain words:** Gives the choked mass flow and its standard deviation from the standard deviations of area, p0, T0, discharge coefficient and R.

**More detail:** The relative variance is the sum of (u_A/A)^2, (u_p0/p0)^2, (u_T0/(2 T0))^2, (u_cd/cd)^2 and (u_R/(2R))^2; k is exact. The value is `cd` times `choked_mass_flow`.

**Inputs:**
- Each of `throat_area`, `p0`, `t0`, `discharge_coefficient` and `r` is a `Measured` number; `k` is a plain number.

**Result:** An `Uncertain` mass flow in kg/s.

**It fails when:**
- The plain call fails or a standard deviation is not valid (`UncertainError`).

**Example:** `nozzle::choked_mass_flow_u(area, p0, t0, cd, 1.4, r)` gives a standard deviation of about 1.2 percent for 1 percent in A, p0 and T0 each.

**Sources:** Same method as `choked_mass_flow`.

### discharge_mass_flow_u

**In plain words:** Gives the discharge mass flow and its standard deviation. The back pressure and k are exact.

**More detail:** Choked: as `choked_mass_flow_u`. Subsonic: the derivative of the flow function of the pressure ratio. At the choking limit the derivative with respect to the back pressure is continuous (zero) and its second derivative has a jump.

**Inputs:**
- `area`, `p0`, `t0`, `r` and `discharge_coefficient` are `Measured` numbers; `back_pressure` and `k` are plain numbers.

**Result:** An `Uncertain` mass flow in kg/s.

**It fails when:**
- The plain call fails or a standard deviation is not valid (`UncertainError`).

**Example:** `nozzle::discharge_mass_flow_u(area, p0, t0, 0.8e6, 1.4, r, cd)` gives an `Uncertain` value with std_dev > 0.

**Sources:** Same method as `discharge_mass_flow`. Gap: no source read for the method; numeric solution or derivation not written.

### thrust_u

**In plain words:** Gives the thrust and its standard deviation.

**More detail:** The relative variance is the sum of the squared relative deviations of the three inputs.

**Inputs:**
- `throat_area`, `p0` and `coefficient` are `Measured` numbers.

**Result:** An `Uncertain` thrust in N.

**It fails when:**
- The plain call fails or a standard deviation is not valid (`UncertainError`).

**Example:** `nozzle::thrust_u(area, p0, coeff)` gives 1500 N with 21 N for 1 percent in area and p0.

**Sources:** Same method as `thrust`.

## Batch calculations (Rust only)

The batch functions take equally sized `gamma`, `mach`, and output slices.
Empty slices are valid. Each output lane holds the scalar value or its error.
Values have the same bits as the scalar call in `f32` and `f64`.
A length error returns `BatchError::LengthMismatch` before any output changes.
The library uses no allocation and works with `no_std`.

### isentropic_temperature_ratio_batch

**In plain words:** Calculates the temperature ratio for many flow states in one call.

**More detail:** The output contains one temperature ratio or error for each input position. Each position, called a lane, follows the scalar formula with the same rounding. The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. All slices must have equal length, and a length error leaves the output unchanged.

**How it fits:** Use [isentropic_temperature_ratio](#isentropic_temperature_ratio) for a single state and for the input ranges of each lane.

Use the input ranges and units of `isentropic_temperature_ratio` for each lane.

**Inputs:** Equally sized `gamma`, `mach` and mutable output slices; each input lane uses the scalar input ranges.

**Result:** The output slice holds each scalar result or error; the call returns `Ok(())` for matching lengths.

**It fails when:** A length differs (`BatchError::LengthMismatch`); scalar errors are stored in the corresponding lane.

**Method:** Apply the scalar relation in stack chunks of at most 64 lanes, with optional SIMD arithmetic.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Same method as `isentropic_temperature_ratio`.

### normal_shock_pressure_ratio_batch

**In plain words:** Calculates the pressure ratio for many normal shocks in one call.

**More detail:** The output contains one shock pressure ratio or error for each input position. Each position, called a lane, follows the scalar formula with the same rounding. The [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the method. All slices must have equal length, and a length error leaves the output unchanged.

**How it fits:** Use [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) for a single state and for the input ranges of each lane.

Use the input ranges and units of `normal_shock_pressure_ratio` for each lane.

**Inputs:** Equally sized `gamma`, `mach` and mutable output slices; each input lane uses the scalar input ranges.

**Result:** The output slice holds each scalar result or error; the call returns `Ok(())` for matching lengths.

**It fails when:** A length differs (`BatchError::LengthMismatch`); scalar errors are stored in the corresponding lane.

**Method:** Apply the scalar relation in stack chunks of at most 64 lanes, with optional SIMD arithmetic.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Same method as `normal_shock_pressure_ratio`.

### batch_kernel

**In plain words:** Tells you which implementation the batch functions use.

**More detail:** The result names the arithmetic implementation selected for batch calls. The choice checks build features and processor support before using instructions that handle several values at once. The [SIMD dispatch](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) supplies the method. The default build uses scalar arithmetic, and enabled SIMD builds can select AVX2 or NEON.

**How it fits:** Call [isentropic_temperature_ratio_batch](#isentropic_temperature_ratio_batch) to perform a batch calculation after inspecting the selected implementation.

**Inputs:** None.

**Result:** A static string naming the selected kernel.

**It fails when:** It does not return an error.

**Method:** Check the compiled features and processor support, then select the available batch kernel.

With default features this returns `"scalar"`. With `simd`, it can return `"avx2"` or `"neon"` when the processor supports that implementation.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/batch.md#batch_kernel`.

## Nozzle flow, compressor work and pipeline formulas

These functions are in the C library and in Python (ctypes). Units are SI: Pa, K, m, kg, s. A bad input gives the invalid-input status (C) or the package error (Python). The Rust names are in `docs/expansion/nozzle-flow-rs.md` and `docs/expansion/pipeline-formulas-and-compression-rs.md`.

#### Nozzle flow

**In plain words:** Gives the mass flow through a nozzle, the pressure ratios at which it chokes, the operating regime for a back pressure, the place of a shock in the divergent part, and the thrust numbers.

**C names:** `rm_comp_nozzle_mass_flow_parameter`, `rm_comp_nozzle_choked_flow_parameter`, `rm_comp_nozzle_mass_flow`, `rm_comp_nozzle_choked_mass_flow`, `rm_comp_nozzle_throat_area_for_mass_flow`, `rm_comp_nozzle_critical_pressure_ratio`, `rm_comp_nozzle_discharge_mass_flow` (writes mass flow, then 1 if choked else 0), `rm_comp_nozzle_pressure_ratios` (writes three ratios), `rm_comp_nozzle_regime` (writes an integer: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded), `rm_comp_nozzle_shock_location` (writes shock Mach, shock area ratio, exit Mach, total pressure ratio), `rm_comp_nozzle_thrust_coefficient`, `rm_comp_nozzle_thrust`, `rm_comp_nozzle_characteristic_velocity`, `rm_comp_nozzle_specific_impulse`. Each has an `_f32` twin. Python has the same names without `rm_comp_`, from `pyrmathfluidcompressible.nozzle_pipeline`; the regime is a name (text).

**It fails when:** an input is outside its range, or the shock location is asked for a regime with no shock inside.

#### Compressor work

**In plain words:** Gives the work to compress a gas (isothermal and isentropic), the temperature rise, the polytropic exponent and efficiency, and the power.

**C names:** `rm_comp_isothermal_work_compression`, `rm_comp_isentropic_work_compression`, `rm_comp_isentropic_t_rise_compression`, `rm_comp_polytropic_exponent`, `rm_comp_polytropic_efficiency_from_exponent`, `rm_comp_isentropic_efficiency_from_polytropic`, `rm_comp_polytropic_efficiency_from_isentropic`, `rm_comp_compression_power`, `rm_comp_compression_power_mass`, each with an `_f32` twin.

#### Pipeline formulas

**In plain words:** Gives the flow in a gas pipeline from eight named formulas, and the inlet pressure, outlet pressure, length or diameter for a given flow.

**C names:** `rm_comp_pipeline_flow`, `rm_comp_pipeline_flow_all` (eight flows), `rm_comp_pipeline_inlet_pressure`, `rm_comp_pipeline_outlet_pressure`, `rm_comp_pipeline_length`, `rm_comp_pipeline_diameter`, each with an `_f32` twin. The input is the struct `rm_comp_pipeline_input` (fields as in Rust). The formula is an integer code in C (0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT) and a name in Python (`weymouth`, `panhandle_a` and so on), with the input as keywords.

**Pipe flow with friction in other languages:** the six pipe-flow functions (`isothermal_choke_pressure_ratio`, `isothermal_mass_flux`, `isothermal_outlet_pressure`, `isothermal_inlet_pressure`, `adiabatic_mass_flux`, `volumetric_flow_at_reference`) are also in Fortran and MATLAB, in `f64` and `f32`.

**Not yet in other languages:** the forms with uncertainty (`_u`, `_propagate`, `_budget`) are in Rust only, Go, Ada, WebAssembly and JavaScript, and the Excel add-in have the plain nozzle, pipeline and compression functions (see their pages); C#, Java, Perl, MATLAB, R, Fortran, COBOL, the XLL add-in and the pyo3 layer do not have these functions yet.


## Independent measured forms for compressor, nozzle, pipe and pipeline inputs

Each form uses `Measured<T>` inputs and returns `Uncertain<T>` (an array for multiple
real output fields). Value bits match the plain call. Precision: the plain value uses
caller precision; slopes and standard deviations use f64 with one rounding.

### isentropic_t_rise_compression_u

Measured form of `isentropic_t_rise_compression`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isentropic_t_rise_compression_u`.

### polytropic_exponent_u

Measured form of `polytropic_exponent`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_exponent_u`.

### polytropic_efficiency_from_exponent_u

Measured form of `polytropic_efficiency_from_exponent`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_efficiency_from_exponent_u`.

### isentropic_efficiency_from_polytropic_u

Measured form of `isentropic_efficiency_from_polytropic`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isentropic_efficiency_from_polytropic_u`.

### polytropic_efficiency_from_isentropic_u

Measured form of `polytropic_efficiency_from_isentropic`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_efficiency_from_isentropic_u`.

### compression_power_u

Measured form of `compression_power`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#compression_power_u`.

### compression_power_mass_u

Measured form of `compression_power_mass`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#compression_power_mass_u`.

### mass_flow_parameter_u

Measured form of `mass_flow_parameter`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#mass_flow_parameter_u`.

### choked_flow_parameter_u

Measured form of `choked_flow_parameter`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#choked_flow_parameter_u`.

### mass_flow_u

Measured form of `mass_flow`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#mass_flow_u`.

### throat_area_for_mass_flow_u

Measured form of `throat_area_for_mass_flow`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#throat_area_for_mass_flow_u`.

### critical_pressure_ratio_u

Measured form of `critical_pressure_ratio`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#critical_pressure_ratio_u`.

### nozzle_pressure_ratios_u

Measured form of `nozzle_pressure_ratios`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#nozzle_pressure_ratios_u`.

### nozzle_shock_location_u

Measured form of `nozzle_shock_location`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#nozzle_shock_location_u`.

### thrust_coefficient_u

Measured form of `thrust_coefficient`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#thrust_coefficient_u`.

### characteristic_velocity_u

Measured form of `characteristic_velocity`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#characteristic_velocity_u`.

### specific_impulse_u

Measured form of `specific_impulse`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#specific_impulse_u`.

### isothermal_choke_pressure_ratio_u

Measured form of `isothermal_choke_pressure_ratio`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_choke_pressure_ratio_u`.

### isothermal_outlet_pressure_u

Measured form of `isothermal_outlet_pressure`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_outlet_pressure_u`.

### isothermal_inlet_pressure_u

Measured form of `isothermal_inlet_pressure`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_inlet_pressure_u`.

### volumetric_flow_at_reference_u

Measured form of `volumetric_flow_at_reference`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#volumetric_flow_at_reference_u`.

### isothermal_mass_flux_u

Measured form of `isothermal_mass_flux`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_mass_flux_u`.

### adiabatic_mass_flux_u

Measured form of `adiabatic_mass_flux`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#adiabatic_mass_flux_u`.

### pipeline_inlet_pressure_u

Measured form of `pipeline_inlet_pressure`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_inlet_pressure_u`.

### pipeline_outlet_pressure_u

Measured form of `pipeline_outlet_pressure`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_outlet_pressure_u`.

### pipeline_length_u

Measured form of `pipeline_length`; units, domains and output order follow the plain function.

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_length_u`.

### pipeline_diameter_u

Measured form of `pipeline_diameter`; units, domains and output order follow the plain function.

These new forms are available in Rust. They are not in the C library or other language
bindings yet; those interfaces require their own task.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_diameter_u`.

