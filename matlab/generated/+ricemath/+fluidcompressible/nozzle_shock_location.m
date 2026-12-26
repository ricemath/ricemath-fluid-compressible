function [out, err] = nozzle_shock_location(area_ratio, back_pressure_ratio, k)
%NOZZLE_SHOCK_LOCATION  Nozzle flow, compressor work and gas pipelines: nozzle shock location.
%   OUT = ricemath.fluidcompressible.nozzle_shock_location(AREA_RATIO, BACK_PRESSURE_RATIO, K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA_RATIO: the exit area over the throat area (no unit)
%     BACK_PRESSURE_RATIO: the back pressure over the stagnation pressure (no unit)
%     K: the ratio of specific heats (no unit)
%   Output: OUT, a numeric array with one row per input element and 4 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_shock_location', 0, area_ratio, back_pressure_ratio, k);
end
