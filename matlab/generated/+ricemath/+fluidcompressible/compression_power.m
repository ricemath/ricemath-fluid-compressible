function [out, err] = compression_power(work_per_mol, molar_flow)
%COMPRESSION_POWER  Nozzle flow, compressor work and gas pipelines: compression power.
%   OUT = ricemath.fluidcompressible.compression_power(WORK_PER_MOL, MOLAR_FLOW)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     WORK_PER_MOL: the work for one mole (J/mol)
%     MOLAR_FLOW: the molar flow (mol/s)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'compression_power', 0, work_per_mol, molar_flow);
end
