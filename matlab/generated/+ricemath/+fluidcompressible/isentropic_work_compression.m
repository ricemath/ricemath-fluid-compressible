function [out, err] = isentropic_work_compression(t1, k, p1, p2, z, eta)
%ISENTROPIC_WORK_COMPRESSION  Nozzle flow, compressor work and gas pipelines: isentropic work compression.
%   OUT = ricemath.fluidcompressible.isentropic_work_compression(T1, K, P1, P2, Z, ETA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     T1: the inlet temperature (kelvin)
%     K: the ratio of specific heats (no unit)
%     P1: the inlet pressure (pascal)
%     P2: the outlet pressure (pascal)
%     Z: the compressibility factor (no unit)
%     ETA: the isentropic efficiency, above 0 and not above 1 (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isentropic_work_compression', 0, t1, k, p1, p2, z, eta);
end
