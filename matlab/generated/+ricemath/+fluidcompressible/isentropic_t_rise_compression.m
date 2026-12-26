function [out, err] = isentropic_t_rise_compression(t1, p1, p2, k, eta)
%ISENTROPIC_T_RISE_COMPRESSION  Nozzle flow, compressor work and gas pipelines: isentropic t rise compression.
%   OUT = ricemath.fluidcompressible.isentropic_t_rise_compression(T1, P1, P2, K, ETA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     T1: the inlet temperature (kelvin)
%     P1: the inlet pressure (pascal)
%     P2: the outlet pressure (pascal)
%     K: the ratio of specific heats (no unit)
%     ETA: the isentropic efficiency, above 0 and not above 1 (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isentropic_t_rise_compression', 0, t1, p1, p2, k, eta);
end
