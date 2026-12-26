function [out, err] = adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss)
%ADIABATIC_MASS_FLUX  Pipe flow with friction: adiabatic mass flux.
%   OUT = ricemath.fluidcompressible.adiabatic_mass_flux(GAMMA, P1, T1, P2, GAS_CONSTANT, LOSS)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     GAMMA: ratio of specific heats (no unit)
%     P1: inlet pressure (Pa)
%     T1: inlet temperature (K)
%     P2: outlet pressure (Pa)
%     GAS_CONSTANT: specific gas constant (J/(kg K))
%     LOSS: friction loss f L / D, Darcy friction factor times length over diameter (no unit)
%   Output: OUT, a numeric array with one row per input element and 6 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'adiabatic_mass_flux', 0, gamma, p1, t1, p2, gas_constant, loss);
end
