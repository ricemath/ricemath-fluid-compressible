function [out, err] = conical_shock_flow_taylor_maccoll(gamma, mach, beta)
%CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL  Conical shocks, shock polars, reflected shocks, vibrational gas: conical shock flow taylor maccoll.
%   OUT = ricemath.fluidcompressible.conical_shock_flow_taylor_maccoll(GAMMA, MACH, BETA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     BETA: wave angle (rad)
%   Output: OUT, a numeric array with one row per input element and 3 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'conical_shock_flow_taylor_maccoll', 0, gamma, mach, beta);
end
