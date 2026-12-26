function [out, err] = polytropic_exponent(k, eta_p)
%POLYTROPIC_EXPONENT  Nozzle flow, compressor work and gas pipelines: polytropic exponent.
%   OUT = ricemath.fluidcompressible.polytropic_exponent(K, ETA_P)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     K: the ratio of specific heats (no unit)
%     ETA_P: the polytropic efficiency (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'polytropic_exponent', 0, k, eta_p);
end
