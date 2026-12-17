function [out, err] = end_wall_reflected_shock_pressure_ratio(gamma, mach)
%END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO  Conical shocks, shock polars, reflected shocks, vibrational gas: end wall reflected shock pressure ratio.
%   OUT = ricemath.fluidcompressible.end_wall_reflected_shock_pressure_ratio(GAMMA, MACH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'end_wall_reflected_shock_pressure_ratio', 0, gamma, mach);
end
