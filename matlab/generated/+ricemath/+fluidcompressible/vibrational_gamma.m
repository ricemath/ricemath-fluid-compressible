function [out, err] = vibrational_gamma(gamma, theta_v, temperature)
%VIBRATIONAL_GAMMA  Conical shocks, shock polars, reflected shocks, vibrational gas: vibrational gamma.
%   OUT = ricemath.fluidcompressible.vibrational_gamma(GAMMA, THETA_V, TEMPERATURE)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     THETA_V: vibration temperature (same unit as the temperatures)
%     TEMPERATURE: static temperature (same unit as theta_v)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'vibrational_gamma', 0, gamma, theta_v, temperature);
end
