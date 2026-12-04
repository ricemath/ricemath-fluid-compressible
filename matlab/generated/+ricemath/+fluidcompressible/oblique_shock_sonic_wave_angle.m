function [out, err] = oblique_shock_sonic_wave_angle(gamma, mach)
%OBLIQUE_SHOCK_SONIC_WAVE_ANGLE  Oblique shock: oblique shock sonic wave angle.
%   OUT = ricemath.fluidcompressible.oblique_shock_sonic_wave_angle(GAMMA, MACH)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'oblique_shock_sonic_wave_angle', 0, gamma, mach);
end
