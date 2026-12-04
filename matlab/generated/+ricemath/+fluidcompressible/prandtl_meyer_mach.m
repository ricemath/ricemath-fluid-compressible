function [out, err] = prandtl_meyer_mach(gamma, nu)
%PRANDTL_MEYER_MACH  Prandtl-Meyer: prandtl meyer mach.
%   OUT = ricemath.fluidcompressible.prandtl_meyer_mach(GAMMA, NU)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     NU: Prandtl-Meyer angle (rad)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'prandtl_meyer_mach', 0, gamma, nu);
end
