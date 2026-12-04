function [out, err] = isentropic_mach_from_area_ratio(gamma, ratio, regime)
%ISENTROPIC_MACH_FROM_AREA_RATIO  Isentropic flow, inverse: isentropic mach from area ratio.
%   OUT = ricemath.fluidcompressible.isentropic_mach_from_area_ratio(GAMMA, RATIO, REGIME)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     RATIO: ratio (no unit)
%     REGIME: regime code, scalar: 0 subsonic, 1 supersonic
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isentropic_mach_from_area_ratio', 1, gamma, ratio, regime);
end
