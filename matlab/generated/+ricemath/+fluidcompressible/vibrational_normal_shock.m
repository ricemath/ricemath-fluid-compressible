function [out, err] = vibrational_normal_shock(gamma, theta_v, mach, temperature)
%VIBRATIONAL_NORMAL_SHOCK  Conical shocks, shock polars, reflected shocks, vibrational gas: vibrational normal shock.
%   OUT = ricemath.fluidcompressible.vibrational_normal_shock(GAMMA, THETA_V, MACH, TEMPERATURE)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     THETA_V: vibration temperature (same unit as the temperatures)
%     MACH: Mach number (no unit)
%     TEMPERATURE: static temperature (same unit as theta_v)
%   Output: OUT, a numeric array with one row per input element and 3 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'vibrational_normal_shock', 0, gamma, theta_v, mach, temperature);
end
