function [out, err] = normal_shock_mach_from_downstream_mach(gamma, mach2)
%NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH  Normal shock, inverse: normal shock mach from downstream mach.
%   OUT = ricemath.fluidcompressible.normal_shock_mach_from_downstream_mach(GAMMA, MACH2)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH2: downstream Mach number (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'normal_shock_mach_from_downstream_mach', 0, gamma, mach2);
end
