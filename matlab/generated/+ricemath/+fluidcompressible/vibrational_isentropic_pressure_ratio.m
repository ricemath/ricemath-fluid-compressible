function [out, err] = vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature)
%VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO  Conical shocks, shock polars, reflected shocks, vibrational gas: vibrational isentropic pressure ratio.
%   OUT = ricemath.fluidcompressible.vibrational_isentropic_pressure_ratio(GAMMA, THETA_V, TOTAL_TEMPERATURE, TEMPERATURE)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     THETA_V: vibration temperature (same unit as the temperatures)
%     TOTAL_TEMPERATURE: total temperature (same unit as theta_v)
%     TEMPERATURE: static temperature (same unit as theta_v)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'vibrational_isentropic_pressure_ratio', 0, gamma, theta_v, total_temperature, temperature);
end
