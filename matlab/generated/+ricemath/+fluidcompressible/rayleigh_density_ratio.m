function [out, err] = rayleigh_density_ratio(gamma, mach)
%RAYLEIGH_DENSITY_RATIO  Rayleigh flow: rayleigh density ratio.
%   OUT = ricemath.fluidcompressible.rayleigh_density_ratio(GAMMA, MACH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'rayleigh_density_ratio', 0, gamma, mach);
end
