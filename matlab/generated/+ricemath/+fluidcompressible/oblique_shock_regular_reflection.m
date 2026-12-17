function [out, err] = oblique_shock_regular_reflection(gamma, mach, beta, branch)
%OBLIQUE_SHOCK_REGULAR_REFLECTION  Conical shocks, shock polars, reflected shocks, vibrational gas: oblique shock regular reflection.
%   OUT = ricemath.fluidcompressible.oblique_shock_regular_reflection(GAMMA, MACH, BETA, BRANCH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     BETA: wave angle (rad)
%     BRANCH: shock branch code, scalar: 0 weak, 1 strong
%   Output: OUT, a numeric array with one row per input element and 6 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'oblique_shock_regular_reflection', 1, gamma, mach, beta, branch);
end
