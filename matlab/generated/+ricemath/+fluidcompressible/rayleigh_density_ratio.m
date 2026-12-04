function out = rayleigh_density_ratio(gamma, mach)
%RAYLEIGH_DENSITY_RATIO  Rayleigh flow: rayleigh density ratio.
%   OUT = ricemath.fluidcompressible.rayleigh_density_ratio(GAMMA, MACH)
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
    out = ricemath_fluidcompressible_call('rayleigh_density_ratio', 0, gamma, mach);
end
