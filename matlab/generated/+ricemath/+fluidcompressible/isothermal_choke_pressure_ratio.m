function [out, err] = isothermal_choke_pressure_ratio(loss)
%ISOTHERMAL_CHOKE_PRESSURE_RATIO  Pipe flow with friction: isothermal choke pressure ratio.
%   OUT = ricemath.fluidcompressible.isothermal_choke_pressure_ratio(LOSS)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     LOSS: friction loss f L / D, Darcy friction factor times length over diameter (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isothermal_choke_pressure_ratio', 0, loss);
end
