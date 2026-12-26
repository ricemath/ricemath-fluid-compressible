function [out, err] = isothermal_work_compression(p1, p2, t, z)
%ISOTHERMAL_WORK_COMPRESSION  Nozzle flow, compressor work and gas pipelines: isothermal work compression.
%   OUT = ricemath.fluidcompressible.isothermal_work_compression(P1, P2, T, Z)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     P1: the inlet pressure (pascal)
%     P2: the outlet pressure (pascal)
%     T: the gas temperature (kelvin)
%     Z: the compressibility factor (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isothermal_work_compression', 0, p1, p2, t, z);
end
