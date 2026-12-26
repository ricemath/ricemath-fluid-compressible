# Methods: conical

All three functions integrate the Taylor-Maccoll equation for a cone in a supersonic stream: `dVr/dtheta = Vt`, `dVt/dtheta = (Vt^2 Vr - c (2 Vr + Vt cot theta)) / (c - Vt^2)` with `c = (gamma-1)/2 (1 - Vr^2 - Vt^2)`, from the start values behind the oblique shock to `Vt = 0` (the cone surface). The valid range is `gamma > 1`, a Mach number above 1, a wave angle between the Mach angle and a right angle. `NoValue` when no cone surface or no attached shock exists. The Taylor-Maccoll paper was not read; these functions are in the gap list.

## conical_shock_flow_taylor_maccoll

Calculates the flow at the cone surface for a wave angle. The code is in `src/conical.rs`; the steps are not written here yet.

## conical_shock_max_cone_angle_taylor_maccoll

Calculates the largest cone angle with an attached shock. The code is in `src/conical.rs`; the steps are not written here yet.

## conical_shock_wave_angle_taylor_maccoll

Calculates the wave angle for a cone angle, on the weak branch. The code is in `src/conical.rs`; the steps are not written here yet.
