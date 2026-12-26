function [out, err] = nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k)
%NOZZLE_THRUST_COEFFICIENT  Nozzle flow, compressor work and gas pipelines: nozzle thrust coefficient.
%   OUT = ricemath.fluidcompressible.nozzle_thrust_coefficient(AREA_RATIO, AMBIENT_PRESSURE_RATIO, K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA_RATIO: the exit area over the throat area (no unit)
%     AMBIENT_PRESSURE_RATIO: the ambient pressure over the chamber pressure (no unit)
%     K: the ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_thrust_coefficient', 0, area_ratio, ambient_pressure_ratio, k);
end
