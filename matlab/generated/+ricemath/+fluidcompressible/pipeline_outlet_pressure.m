function [out, err] = pipeline_outlet_pressure(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)
%PIPELINE_OUTLET_PRESSURE  Nozzle flow, compressor work and gas pipelines: pipeline outlet pressure.
%   OUT = ricemath.fluidcompressible.pipeline_outlet_pressure(SG, T_AVG, LENGTH, DIAMETER, P1, P2, Z_AVG, EFFICIENCY, VISCOSITY, T_STD, P_STD, Q, FORMULA)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     SG: gas specific gravity (no unit)
%     T_AVG: average gas temperature (K)
%     LENGTH: pipe length (m)
%     DIAMETER: pipe diameter (m)
%     P1: inlet pressure (Pa)
%     P2: outlet pressure (Pa)
%     Z_AVG: average compressibility factor (no unit)
%     EFFICIENCY: pipeline efficiency (no unit)
%     VISCOSITY: gas viscosity (Pa s)
%     T_STD: standard temperature (K)
%     P_STD: standard pressure (Pa)
%     Q: the volume flow at the standard state (m^3/s)
%     FORMULA: the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (no unit)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'pipeline_outlet_pressure', 1, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula);
end
