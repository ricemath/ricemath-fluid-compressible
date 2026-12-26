function [out, err] = polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)
%POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC  Nozzle flow, compressor work and gas pipelines: polytropic efficiency from isentropic.
%   OUT = ricemath.fluidcompressible.polytropic_efficiency_from_isentropic(PRESSURE_RATIO, K, ETA_S)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     PRESSURE_RATIO: the outlet pressure over the inlet pressure (no unit)
%     K: the ratio of specific heats (no unit)
%     ETA_S: the isentropic efficiency (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'polytropic_efficiency_from_isentropic', 0, pressure_ratio, k, eta_s);
end
