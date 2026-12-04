function out = isentropic_area_ratio(gamma, mach)
%ISENTROPIC_AREA_RATIO  Isentropic flow: isentropic area ratio.
%   OUT = ricemath.fluidcompressible.isentropic_area_ratio(GAMMA, MACH)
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
    out = ricemath_fluidcompressible_call('isentropic_area_ratio', 0, gamma, mach);
end
