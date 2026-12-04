function [out, err] = prandtl_meyer_max_angle(gamma)
%PRANDTL_MEYER_MAX_ANGLE  Prandtl-Meyer: prandtl meyer max angle.
%   OUT = ricemath.fluidcompressible.prandtl_meyer_max_angle(GAMMA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'prandtl_meyer_max_angle', 0, gamma);
end
