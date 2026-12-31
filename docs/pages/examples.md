# Worked examples

These examples show daily gas-dynamics work with this library. Each one uses a perfect gas with a specific heat ratio of 1.4.

## Find the pressure rise across a normal shock in a supersonic inlet

A supersonic air stream at Mach 2.0 enters a shock. The ratio of specific heats is 1.4 (dimensionless). The code gives the Mach number, the pressure ratio and the temperature ratio after the shock.

```rust
use ricemath_fluid_compressible::{
    normal_shock_mach, normal_shock_pressure_ratio, normal_shock_temperature_ratio,
};
let gamma = 1.4_f64;
let m1 = 2.0;
let m2 = normal_shock_mach(gamma, m1).unwrap();
let p21 = normal_shock_pressure_ratio(gamma, m1).unwrap();
let t21 = normal_shock_temperature_ratio(gamma, m1).unwrap();
println!("M2 = {m2}, p2/p1 = {p21}, T2/T1 = {t21}");
```

```python
import pyrmathfluidcompressible as flow
gamma = 1.4
m1 = 2.0
m2 = flow.normal_shock_mach(gamma, m1)
p21 = flow.normal_shock_pressure_ratio(gamma, m1)
t21 = flow.normal_shock_temperature_ratio(gamma, m1)
print(f"M2 = {m2}, p2/p1 = {p21}, T2/T1 = {t21}")
```

Printed: `M2 = 0.5773502691896257, p2/p1 = 4.5, T2/T1 = 1.6874999999999998`

The air slows to Mach 0.58 and its static pressure rises 4.5 times. Use this to size the inlet walls for the higher load.

## Find the friction length of a pipe at Mach 0.5

Air flows in a constant-area pipe at Mach 0.5. The code gives the static pressure ratio p/p* and the friction parameter 4fL*/D (dimensionless). Here p* is the pressure at the choke point, f is the Fanning friction factor, L* is the length to choke and D is the diameter.

```rust
use ricemath_fluid_compressible::{fanno_friction_parameter, fanno_pressure_ratio};
let gamma = 1.4_f64;
let m = 0.5;
let p_over_pstar = fanno_pressure_ratio(gamma, m).unwrap();
let four_fl = fanno_friction_parameter(gamma, m).unwrap();
println!("p/p* = {p_over_pstar}, 4fL*/D = {four_fl}");
```

```python
import pyrmathfluidcompressible as flow
gamma = 1.4
m = 0.5
p_over_pstar = flow.fanno_pressure_ratio(gamma, m)
four_fl = flow.fanno_friction_parameter(gamma, m)
print(f"p/p* = {p_over_pstar}, 4fL*/D = {four_fl}")
```

Printed: `p/p* = 2.138089935299395, 4fL*/D = 1.069060312718256`

The friction length L* equals 1.07 times D divided by 4f. Use this to check that the pipe is long enough for the friction loss.

## Find the turning angle of a supersonic expansion at Mach 2.0

A supersonic flow at Mach 2.0 turns through a corner and expands. The code gives the Prandtl-Meyer angle nu in radians. The example converts it to degrees for the drawing.

```rust
use ricemath_fluid_compressible::prandtl_meyer_angle;
let gamma = 1.4_f64;
let m1 = 2.0;
let nu = prandtl_meyer_angle(gamma, m1).unwrap();
println!("nu = {} deg", nu.to_degrees());
```

```python
import math
import pyrmathfluidcompressible as flow
gamma = 1.4
m1 = 2.0
nu = flow.prandtl_meyer_angle(gamma, m1)
print(f"nu = {math.degrees(nu)} deg")
```

Printed: `nu = 26.379760813416457 deg`

The flow turns 26.38 degrees at this corner. Use this value to set the angle of the expansion wall.
