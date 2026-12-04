function [out, err] = expansion_fan_mach(gamma, mach, turn)
%EXPANSION_FAN_MACH  Prandtl-Meyer: expansion fan mach.
%   OUT = ricemath.fluidcompressible.expansion_fan_mach(GAMMA, MACH, TURN)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     MACH: Mach number (no unit)
%     TURN: turn angle (rad)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'expansion_fan_mach', 0, gamma, mach, turn);
end
