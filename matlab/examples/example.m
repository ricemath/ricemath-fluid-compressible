% Perfect-gas flow through the C library. Angles are in radians.
% Copyright (c) 2026 Kevin J. Rice
fprintf('T0/T = %.12g\n', ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2));
fprintf('Shock M2 = %.12g\n', ricemath.fluidcompressible.normal_shock_mach(1.4, 2));
fprintf('Prandtl-Meyer angle = %.12g\n', ricemath.fluidcompressible.prandtl_meyer_angle(1.4, 2));
fprintf('Fanno p/p* = %.12g\n', ricemath.fluidcompressible.fanno_pressure_ratio(1.4, 2));
fprintf('Rayleigh T0/T0* = %.12g\n', ...
        ricemath.fluidcompressible.rayleigh_total_temperature_ratio(1.4, 2));
[result, err] = ricemath.fluidcompressible.isentropic_temperature_ratio(0.5, 2);
fprintf('Error: %.12g %s (%s)\n', err.status, err.kind_name, err.message);
