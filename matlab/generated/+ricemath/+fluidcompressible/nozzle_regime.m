function [out, err] = nozzle_regime(area_ratio, back_pressure_ratio, k)
%NOZZLE_REGIME  Nozzle flow, compressor work and gas pipelines: nozzle regime.
%   OUT = ricemath.fluidcompressible.nozzle_regime(AREA_RATIO, BACK_PRESSURE_RATIO, K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA_RATIO: the exit area over the throat area (no unit)
%     BACK_PRESSURE_RATIO: the back pressure over the stagnation pressure (no unit)
%     K: the ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_regime', 0, area_ratio, back_pressure_ratio, k);
end
