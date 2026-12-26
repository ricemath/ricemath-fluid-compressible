function [out, err] = isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)
%ISOTHERMAL_OUTLET_PRESSURE  Pipe flow with friction: isothermal outlet pressure.
%   OUT = ricemath.fluidcompressible.isothermal_outlet_pressure(P1, MASS_FLUX, TEMPERATURE, GAS_CONSTANT, FRICTION_FACTOR, LENGTH, DIAMETER)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     P1: inlet pressure (Pa)
%     MASS_FLUX: mass flux (kg/(m^2 s))
%     TEMPERATURE: static temperature (same unit as theta_v)
%     GAS_CONSTANT: specific gas constant (J/(kg K))
%     FRICTION_FACTOR: Darcy friction factor (no unit)
%     LENGTH: pipe length (m)
%     DIAMETER: pipe diameter (m)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isothermal_outlet_pressure', 0, p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter);
end
