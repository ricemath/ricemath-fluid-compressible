function [out, err] = nozzle_mass_flow_parameter(mach, k)
%NOZZLE_MASS_FLOW_PARAMETER  Nozzle flow, compressor work and gas pipelines: nozzle mass flow parameter.
%   OUT = ricemath.fluidcompressible.nozzle_mass_flow_parameter(MACH, K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     MACH: the Mach number (no unit)
%     K: the ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_mass_flow_parameter', 0, mach, k);
end
