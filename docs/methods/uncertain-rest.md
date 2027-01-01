# Independent first-order measured forms

These forms implement the work packet's definition of independent first-order
uncertainty. No outside source was read for this operator. The source status of
each underlying physical function remains in its own bibliography entry.

Write the plain scalar or vector function as F(x), with inputs x_i and their
independent standard deviations u_i. Linearize each real output:
F_j(x + dx) = F_j(x) + sum_i (partial F_j / partial x_i) dx_i.
The independent inputs have zero cross covariance, so the variance of output j
is sum_i (partial F_j / partial x_i)^2 u_i^2. The result's value is evaluated
by the original plain function in caller precision, without reconstruction.
The standard deviation uses f64 and rounds once to the caller's type.

For the four simple product/quotient forms the gradients below go through the
existing analytic propagation helper. For the other forms `numeric_slope`
computes second-order left and right slopes at step h, plus central differences
at h and h/2 and their Richardson extrapolation. A slope is accepted only when
both sides and step widths agree under the stated truncation and roundoff
bounds. It retries eight steps, each a quarter of its predecessor. At a domain
edge it checks one-sided extrapolations instead. A corner, step, nonfinite slope
or failure to agree returns Unavailable. An exact input is never varied.
The variance norm is accumulated with hypot to avoid squaring overflow.
This is a local first-order estimate, not a guarantee for large deviations.

Inputs within two standard deviations of the plain domain boundary produce a
NearLimit warning. Plain-domain errors are returned before slope evaluation.
Discrete result fields have no uncertainty value; only real fields are returned.
Each returned deviation has the units of its corresponding plain output.

## isentropic_t_rise_compression_u

The operator above is applied to `isentropic_t_rise_compression` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## polytropic_exponent_u

The operator above is applied to `polytropic_exponent` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## polytropic_efficiency_from_exponent_u

The operator above is applied to `polytropic_efficiency_from_exponent` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## isentropic_efficiency_from_polytropic_u

The operator above is applied to `isentropic_efficiency_from_polytropic` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## polytropic_efficiency_from_isentropic_u

The operator above is applied to `polytropic_efficiency_from_isentropic` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## compression_power_u

The operator above is applied to `compression_power` with the same units and input domain.
For F(w, n) = w n, the gradient is [n, w].
Plain errors and failure to obtain a single finite local slope return an error.

## compression_power_mass_u

The operator above is applied to `compression_power_mass` with the same units and input domain.
For F(w, M, m) = w m / M, the gradient is [m/M, -w m/M², w/M].
Plain errors and failure to obtain a single finite local slope return an error.

## mass_flow_parameter_u

The operator above is applied to `mass_flow_parameter` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## choked_flow_parameter_u

The operator above is applied to `choked_flow_parameter` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## mass_flow_u

The operator above is applied to `mass_flow` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## throat_area_for_mass_flow_u

The operator above is applied to `throat_area_for_mass_flow` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## critical_pressure_ratio_u

The operator above is applied to `critical_pressure_ratio` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## nozzle_pressure_ratios_u

The operator above is applied to `nozzle_pressure_ratios` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## nozzle_shock_location_u

The operator above is applied to `nozzle_shock_location` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## thrust_coefficient_u

The operator above is applied to `thrust_coefficient` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## characteristic_velocity_u

The operator above is applied to `characteristic_velocity` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## specific_impulse_u

The operator above is applied to `specific_impulse` with the same units and input domain.
For F(C, c) = C c / g0, the gradient is [c/g0, C/g0], with the same g0 = 196133/20000 m/s² as the plain function.
Plain errors and failure to obtain a single finite local slope return an error.

## isothermal_choke_pressure_ratio_u

The operator above is applied to `isothermal_choke_pressure_ratio` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## isothermal_outlet_pressure_u

The operator above is applied to `isothermal_outlet_pressure` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## isothermal_inlet_pressure_u

The operator above is applied to `isothermal_inlet_pressure` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## volumetric_flow_at_reference_u

The operator above is applied to `volumetric_flow_at_reference` with the same units and input domain.
For F(m, R, p, T) = m R T / p, the gradient is [R T/p, m T/p, -m R T/p², m R/p].
Plain errors and failure to obtain a single finite local slope return an error.

## isothermal_mass_flux_u

The operator above is applied to `isothermal_mass_flux` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## adiabatic_mass_flux_u

The operator above is applied to `adiabatic_mass_flux` with the same units and input domain.
Slopes of every returned real field are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## pipeline_inlet_pressure_u

The operator above is applied to `pipeline_inlet_pressure` with the same units and input domain.
Every real field is measured, plus flow q; the ignored inverse field has zero sensitivity.
The chosen empirical formula is held fixed. Slopes are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## pipeline_outlet_pressure_u

The operator above is applied to `pipeline_outlet_pressure` with the same units and input domain.
Every real field is measured, plus flow q; the ignored inverse field has zero sensitivity.
The chosen empirical formula is held fixed. Slopes are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## pipeline_length_u

The operator above is applied to `pipeline_length` with the same units and input domain.
Every real field is measured, plus flow q; the ignored inverse field has zero sensitivity.
The chosen empirical formula is held fixed. Slopes are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

## pipeline_diameter_u

The operator above is applied to `pipeline_diameter` with the same units and input domain.
Every real field is measured, plus flow q; the ignored inverse field has zero sensitivity.
The chosen empirical formula is held fixed. Slopes are checked numerically.
Plain errors and failure to obtain a single finite local slope return an error.

