# Copyright (c) 2026 Kevin J. Rice
# Stubs of pyrmathfluidcompressible.high_speed, whose functions one factory makes.
# Argument order: that of the Rust functions (docs/expansion/x28-conical-shocks-taylor-maccol.md).
from collections.abc import Callable
from typing import Any, NamedTuple

_backend: str
_SPECS: dict[str, tuple[int, str, bool, Any]]

class ConeFlow(NamedTuple):
    cone_angle: float
    surface_mach: float
    surface_pressure_ratio: float

class RegularReflection(NamedTuple):
    deflection: float
    intermediate_mach: float
    reflected_wave_angle: float
    wall_angle: float
    downstream_mach: float
    pressure_ratio: float

class VibrationalShock(NamedTuple):
    pressure_ratio: float
    density_ratio: float
    temperature_ratio: float

conical_shock_flow_taylor_maccoll: Callable[[float, float, float], ConeFlow]
conical_shock_flow_taylor_maccoll_f32: Callable[[float, float, float], ConeFlow]
conical_shock_max_cone_angle_taylor_maccoll: Callable[[float, float], float]
conical_shock_max_cone_angle_taylor_maccoll_f32: Callable[[float, float], float]
conical_shock_wave_angle_taylor_maccoll: Callable[[float, float, float, int], float]
conical_shock_wave_angle_taylor_maccoll_f32: Callable[[float, float, float, int], float]
shock_polar_velocity: Callable[[float, float, float], tuple[float, float]]
shock_polar_velocity_f32: Callable[[float, float, float], tuple[float, float]]
shock_polar_pressure: Callable[[float, float, float], tuple[float, float]]
shock_polar_pressure_f32: Callable[[float, float, float], tuple[float, float]]
oblique_shock_regular_reflection: Callable[[float, float, float, int], RegularReflection]
oblique_shock_regular_reflection_f32: Callable[[float, float, float, int], RegularReflection]
end_wall_reflected_shock_pressure_ratio: Callable[[float, float], float]
end_wall_reflected_shock_pressure_ratio_f32: Callable[[float, float], float]
vibrational_gamma: Callable[[float, float, float], float]
vibrational_gamma_f32: Callable[[float, float, float], float]
vibrational_isentropic_mach: Callable[[float, float, float, float], float]
vibrational_isentropic_mach_f32: Callable[[float, float, float, float], float]
vibrational_isentropic_pressure_ratio: Callable[[float, float, float, float], float]
vibrational_isentropic_pressure_ratio_f32: Callable[[float, float, float, float], float]
vibrational_normal_shock: Callable[[float, float, float, float], VibrationalShock]
vibrational_normal_shock_f32: Callable[[float, float, float, float], VibrationalShock]
