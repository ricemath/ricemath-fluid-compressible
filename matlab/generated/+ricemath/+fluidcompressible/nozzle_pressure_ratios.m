function [out, err] = nozzle_pressure_ratios(area_ratio, k)
%NOZZLE_PRESSURE_RATIOS  Nozzle flow, compressor work and gas pipelines: nozzle pressure ratios.
%   OUT = ricemath.fluidcompressible.nozzle_pressure_ratios(AREA_RATIO, K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA_RATIO: the exit area over the throat area (no unit)
%     K: the ratio of specific heats (no unit)
%   Output: OUT, a numeric array with one row per input element and 3 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_pressure_ratios', 0, area_ratio, k);
end
