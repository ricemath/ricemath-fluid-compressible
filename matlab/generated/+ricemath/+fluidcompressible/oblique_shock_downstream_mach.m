function out = oblique_shock_downstream_mach(gamma, mach, beta)
%OBLIQUE_SHOCK_DOWNSTREAM_MACH  Oblique shock: oblique shock downstream mach.
%   OUT = ricemath.fluidcompressible.oblique_shock_downstream_mach(GAMMA, MACH, BETA)
%   calls the C library through the MEX gateway.
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     BETA: wave angle (rad)
%   Output:
%     OUT: the result, with the broadcast shape of the inputs.
%     A single input gives a single result.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_fluidcompressible_call('oblique_shock_downstream_mach', 0, gamma, mach, beta);
end
