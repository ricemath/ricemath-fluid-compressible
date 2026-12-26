function [out, err] = nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)
%NOZZLE_DISCHARGE_MASS_FLOW  Nozzle flow, compressor work and gas pipelines: nozzle discharge mass flow.
%   OUT = ricemath.fluidcompressible.nozzle_discharge_mass_flow(AREA, P0, T0, BACK_PRESSURE, K, R, DISCHARGE_COEFFICIENT)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA: the throat area (square metre)
%     P0: the stagnation pressure (pascal)
%     T0: the stagnation temperature (kelvin)
%     BACK_PRESSURE: the pressure after the nozzle (pascal)
%     K: the ratio of specific heats (no unit)
%     R: the gas constant of the gas (J/(kg K))
%     DISCHARGE_COEFFICIENT: the discharge coefficient (no unit)
%   Output: OUT, a numeric array with one row per input element and 2 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_discharge_mass_flow', 0, area, p0, t0, back_pressure, k, r, discharge_coefficient);
end
