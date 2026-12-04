function out = rayleigh_total_pressure_ratio(gamma, mach)
%RAYLEIGH_TOTAL_PRESSURE_RATIO  Rayleigh flow: rayleigh total pressure ratio.
%   OUT = ricemath.fluidcompressible.rayleigh_total_pressure_ratio(GAMMA, MACH)
%   calls the C library through the MEX gateway.
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%   Output:
%     OUT: the result, with the broadcast shape of the inputs.
%     A single input gives a single result.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_fluidcompressible_call('rayleigh_total_pressure_ratio', 0, gamma, mach);
end
