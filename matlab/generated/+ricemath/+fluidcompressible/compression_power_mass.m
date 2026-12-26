function [out, err] = compression_power_mass(work_per_mol, molar_mass, mass_flow)
%COMPRESSION_POWER_MASS  Nozzle flow, compressor work and gas pipelines: compression power mass.
%   OUT = ricemath.fluidcompressible.compression_power_mass(WORK_PER_MOL, MOLAR_MASS, MASS_FLOW)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     WORK_PER_MOL: the work for one mole (J/mol)
%     MOLAR_MASS: the molar mass of the gas (kg/mol)
%     MASS_FLOW: the mass flow (kg/s)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'compression_power_mass', 0, work_per_mol, molar_mass, mass_flow);
end
