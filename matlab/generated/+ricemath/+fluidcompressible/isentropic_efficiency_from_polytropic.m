function [out, err] = isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)
%ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC  Nozzle flow, compressor work and gas pipelines: isentropic efficiency from polytropic.
%   OUT = ricemath.fluidcompressible.isentropic_efficiency_from_polytropic(PRESSURE_RATIO, K, ETA_P)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     PRESSURE_RATIO: the outlet pressure over the inlet pressure (no unit)
%     K: the ratio of specific heats (no unit)
%     ETA_P: the polytropic efficiency (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'isentropic_efficiency_from_polytropic', 0, pressure_ratio, k, eta_p);
end
