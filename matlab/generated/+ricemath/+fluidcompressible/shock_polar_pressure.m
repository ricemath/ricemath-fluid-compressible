function [out, err] = shock_polar_pressure(gamma, mach, beta)
%SHOCK_POLAR_PRESSURE  Conical shocks, shock polars, reflected shocks, vibrational gas: shock polar pressure.
%   OUT = ricemath.fluidcompressible.shock_polar_pressure(GAMMA, MACH, BETA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     BETA: wave angle (rad)
%   Output: OUT, a numeric array with one row per input element and 2 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'shock_polar_pressure', 0, gamma, mach, beta);
end
