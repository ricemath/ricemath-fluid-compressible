function out = isentropic_mach_from_temperature_ratio(gamma, ratio)
%ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO  Isentropic flow, inverse: isentropic mach from temperature ratio.
%   OUT = ricemath.fluidcompressible.isentropic_mach_from_temperature_ratio(GAMMA, RATIO)
%   calls the C library through the MEX gateway.
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     RATIO: ratio (no unit)
%   Output:
%     OUT: the result, with the broadcast shape of the inputs.
%     A single input gives a single result.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_fluidcompressible_call('isentropic_mach_from_temperature_ratio', 0, gamma, ratio);
end
