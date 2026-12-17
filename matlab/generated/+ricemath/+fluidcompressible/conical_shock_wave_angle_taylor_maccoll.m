function [out, err] = conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch)
%CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL  Conical shocks, shock polars, reflected shocks, vibrational gas: conical shock wave angle taylor maccoll.
%   OUT = ricemath.fluidcompressible.conical_shock_wave_angle_taylor_maccoll(GAMMA, MACH, THETA, BRANCH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     THETA: flow deflection angle (rad)
%     BRANCH: shock branch code, scalar: 0 weak, 1 strong
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'conical_shock_wave_angle_taylor_maccoll', 1, gamma, mach, theta, branch);
end
