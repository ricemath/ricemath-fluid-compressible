function [out, err] = volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature)
%VOLUMETRIC_FLOW_AT_REFERENCE  Pipe flow with friction: volumetric flow at reference.
%   OUT = ricemath.fluidcompressible.volumetric_flow_at_reference(MASS_FLOW, GAS_CONSTANT, REFERENCE_PRESSURE, REFERENCE_TEMPERATURE)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     MASS_FLOW: mass flow (kg/s)
%     GAS_CONSTANT: specific gas constant (J/(kg K))
%     REFERENCE_PRESSURE: reference pressure (Pa)
%     REFERENCE_TEMPERATURE: reference temperature (K)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'volumetric_flow_at_reference', 0, mass_flow, gas_constant, reference_pressure, reference_temperature);
end
