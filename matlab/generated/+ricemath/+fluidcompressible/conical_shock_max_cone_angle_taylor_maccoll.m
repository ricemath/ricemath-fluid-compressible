function [out, err] = conical_shock_max_cone_angle_taylor_maccoll(gamma, mach)
%CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL  Conical shocks, shock polars, reflected shocks, vibrational gas: conical shock max cone angle taylor maccoll.
%   OUT = ricemath.fluidcompressible.conical_shock_max_cone_angle_taylor_maccoll(GAMMA, MACH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'conical_shock_max_cone_angle_taylor_maccoll', 0, gamma, mach);
end
