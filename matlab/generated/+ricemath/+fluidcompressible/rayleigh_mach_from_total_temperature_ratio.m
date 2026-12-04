function [out, err] = rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)
%RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO  Rayleigh flow, inverse with a regime: rayleigh mach from total temperature ratio.
%   OUT = ricemath.fluidcompressible.rayleigh_mach_from_total_temperature_ratio(GAMMA, RATIO, REGIME)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     RATIO: ratio (no unit)
%     REGIME: regime code, scalar: 0 subsonic, 1 supersonic
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'rayleigh_mach_from_total_temperature_ratio', 1, gamma, ratio, regime);
end
