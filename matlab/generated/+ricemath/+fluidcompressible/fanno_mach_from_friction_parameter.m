function [out, err] = fanno_mach_from_friction_parameter(gamma, value, regime)
%FANNO_MACH_FROM_FRICTION_PARAMETER  Fanno flow, inverse with a regime: fanno mach from friction parameter.
%   OUT = ricemath.fluidcompressible.fanno_mach_from_friction_parameter(GAMMA, VALUE, REGIME)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     VALUE: function value (no unit)
%     REGIME: regime code, scalar: 0 subsonic, 1 supersonic
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   [OUT, ERR] returns [] and error details on a C error; ERR is [] on success.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'fanno_mach_from_friction_parameter', 1, gamma, value, regime);
end
