function [out, err] = oblique_shock_wave_angle(gamma, mach, theta, branch)
%OBLIQUE_SHOCK_WAVE_ANGLE  Oblique wave angle: oblique shock wave angle.
%   OUT = ricemath.fluidcompressible.oblique_shock_wave_angle(GAMMA, MACH, THETA, BRANCH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     THETA: flow deflection angle (rad)
%     BRANCH: shock branch code, scalar: 0 weak, 1 strong
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'oblique_shock_wave_angle', 1, gamma, mach, theta, branch);
end
