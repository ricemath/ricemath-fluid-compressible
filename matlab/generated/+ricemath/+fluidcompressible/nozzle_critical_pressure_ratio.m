function [out, err] = nozzle_critical_pressure_ratio(k)
%NOZZLE_CRITICAL_PRESSURE_RATIO  Nozzle flow, compressor work and gas pipelines: nozzle critical pressure ratio.
%   OUT = ricemath.fluidcompressible.nozzle_critical_pressure_ratio(K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     K: the ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_critical_pressure_ratio', 0, k);
end
