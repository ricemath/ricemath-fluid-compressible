function [out, err] = nozzle_specific_impulse(thrust_coefficient, characteristic_velocity)
%NOZZLE_SPECIFIC_IMPULSE  Nozzle flow, compressor work and gas pipelines: nozzle specific impulse.
%   OUT = ricemath.fluidcompressible.nozzle_specific_impulse(THRUST_COEFFICIENT, CHARACTERISTIC_VELOCITY)
%
%   Inputs (real arrays, broadcast to one size; scalars expand):
%     THRUST_COEFFICIENT: the thrust coefficient (no unit)
%     CHARACTERISTIC_VELOCITY: the characteristic velocity c* (m/s)
%   Output: OUT, the result, with the broadcast shape of the inputs (single in, single out).
%   Errors: ricemath:fluidcompressible:<kind>, one of
%     invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_fluidcompressible_call(nargout, 'nozzle_specific_impulse', 0, thrust_coefficient, characteristic_velocity);
end
