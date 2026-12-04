function out = oblique_shock_sonic_deflection(gamma, mach)
%OBLIQUE_SHOCK_SONIC_DEFLECTION  Oblique shock: oblique shock sonic deflection.
%   OUT = ricemath.fluidcompressible.oblique_shock_sonic_deflection(GAMMA, MACH)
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
    out = ricemath_fluidcompressible_call('oblique_shock_sonic_deflection', 0, gamma, mach);
end
