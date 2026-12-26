function [out, err] = polytropic_efficiency_from_exponent(k, n)
%POLYTROPIC_EFFICIENCY_FROM_EXPONENT  Nozzle flow, compressor work and gas pipelines: polytropic efficiency from exponent.
%   OUT = ricemath.fluidcompressible.polytropic_efficiency_from_exponent(K, N)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     K: the ratio of specific heats (no unit)
%     N: the polytropic exponent (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'polytropic_efficiency_from_exponent', 0, k, n);
end
