function [out, err] = nozzle_mass_flow(area, mach, p0, t0, k, r)
%NOZZLE_MASS_FLOW  Nozzle flow, compressor work and gas pipelines: nozzle mass flow.
%   OUT = ricemath.fluidcompressible.nozzle_mass_flow(AREA, MACH, P0, T0, K, R)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     AREA: the flow area (square metre)
%     MACH: the Mach number at that area (no unit)
%     P0: the stagnation pressure (pascal)
%     T0: the stagnation temperature (kelvin)
%     K: the ratio of specific heats (no unit)
%     R: the gas constant of the gas (J/(kg K))
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_mass_flow', 0, area, mach, p0, t0, k, r);
end
