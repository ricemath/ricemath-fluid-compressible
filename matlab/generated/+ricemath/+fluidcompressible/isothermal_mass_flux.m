function [out, err] = isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter)
%ISOTHERMAL_MASS_FLUX  Pipe flow with friction: isothermal mass flux.
%   OUT = ricemath.fluidcompressible.isothermal_mass_flux(P1, P2, TEMPERATURE, GAS_CONSTANT, FRICTION_FACTOR, LENGTH, DIAMETER)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     P1: inlet pressure (Pa)
%     P2: outlet pressure (Pa)
%     TEMPERATURE: static temperature (same unit as theta_v)
%     GAS_CONSTANT: specific gas constant (J/(kg K))
%     FRICTION_FACTOR: Darcy friction factor (no unit)
%     LENGTH: pipe length (m)
%     DIAMETER: pipe diameter (m)
%   Output: OUT, a numeric array with one row per input element and 3 columns (single in, single out); the columns are the results of the C header order.
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isothermal_mass_flux', 0, p1, p2, temperature, gas_constant, friction_factor, length, diameter);
end
