function [out, err] = nozzle_choked_flow_parameter(k)
%NOZZLE_CHOKED_FLOW_PARAMETER  Nozzle flow, compressor work and gas pipelines: nozzle choked flow parameter.
%   OUT = ricemath.fluidcompressible.nozzle_choked_flow_parameter(K)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     K: the ratio of specific heats (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_choked_flow_parameter', 0, k);
end
