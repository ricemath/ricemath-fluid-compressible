function out = normal_shock_mach_from_downstream_mach(gamma, mach2)
%NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH  Normal shock, inverse: normal shock mach from downstream mach.
%   OUT = ricemath.fluidcompressible.normal_shock_mach_from_downstream_mach(GAMMA, MACH2)
%   calls the C library through the MEX gateway.
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH2: downstream Mach number (no unit)
%   Output:
%     OUT: the result, with the broadcast shape of the inputs.
%     A single input gives a single result.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_fluidcompressible_call('normal_shock_mach_from_downstream_mach', 0, gamma, mach2);
end
