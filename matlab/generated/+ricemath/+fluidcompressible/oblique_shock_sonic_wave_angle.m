function out = oblique_shock_sonic_wave_angle(gamma, mach)
%OBLIQUE_SHOCK_SONIC_WAVE_ANGLE  Oblique shock: oblique shock sonic wave angle.
%   OUT = ricemath.fluidcompressible.oblique_shock_sonic_wave_angle(GAMMA, MACH)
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
    out = ricemath_fluidcompressible_call('oblique_shock_sonic_wave_angle', 0, gamma, mach);
end
