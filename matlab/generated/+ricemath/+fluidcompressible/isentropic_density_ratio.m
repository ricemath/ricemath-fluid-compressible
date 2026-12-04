function [out, err] = isentropic_density_ratio(gamma, mach)
%ISENTROPIC_DENSITY_RATIO  Isentropic flow: isentropic density ratio.
%   OUT = ricemath.fluidcompressible.isentropic_density_ratio(GAMMA, MACH)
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
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isentropic_density_ratio', 0, gamma, mach);
end
