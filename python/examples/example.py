# Copyright (c) 2026 Kevin J. Rice
"""Print the same results and error detail as capi/examples/example.c."""

import sys

import ricemath_fluid_compressible as fluid

sys.stdout.write(f"{fluid.isentropic_pressure_ratio(1.4, 2):.17g}\n")
sys.stdout.write(f"{fluid.isentropic_area_ratio_f32(1.4, 2):.9g}\n")
sys.stdout.write(f"{fluid.normal_shock_mach(1.4, 2):.17g}\n")
sys.stdout.write(f"{fluid.normal_shock_total_pressure_ratio(1.4, 2):.17g}\n")
for regime in (fluid.Regime.SUBSONIC, fluid.Regime.SUPERSONIC):
    sys.stdout.write(f"{fluid.isentropic_mach_from_area_ratio(1.4, 1.6875, regime):.17g}\n")
for branch in (0, 1):  # weak, strong
    sys.stdout.write(f"{fluid.oblique_shock_wave_angle(1.4, 2, 0.2, branch):.17g}\n")
sys.stdout.write(f"{fluid.prandtl_meyer_angle(1.4, 2):.17g}\n")
try:
    fluid.isentropic_pressure_ratio(1, 2)
except fluid.InvalidInputError as error:
    sys.stdout.write(
        f"{error.status} {error.kind_name} {error.position} {error.name}: {error.reason}\n"
    )
