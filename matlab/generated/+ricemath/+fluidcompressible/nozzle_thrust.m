function [out, err] = nozzle_thrust(throat_area, p0, coefficient)
%NOZZLE_THRUST  Nozzle flow, compressor work and gas pipelines: nozzle thrust.
%   OUT = ricemath.fluidcompressible.nozzle_thrust(THROAT_AREA, P0, COEFFICIENT)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     THROAT_AREA: the throat area (square metre)
%     P0: the chamber pressure (pascal)
%     COEFFICIENT: the thrust coefficient (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_thrust', 0, throat_area, p0, coefficient);
end
