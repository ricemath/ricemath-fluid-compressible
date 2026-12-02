"""Write the fixtures of ricemath-fluid-compressible and their MANIFEST.

Run from the repository root (about 1 to 2 minutes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method differs
from the oracle on whether a value exists, or when a row cannot be computed.
"""

import argparse
import hashlib
import importlib
import itertools
import pathlib
import platform
import sys
from collections.abc import Callable
from dataclasses import dataclass
from functools import partial
from typing import cast

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

# Oracle packages are runtime requirements, separate from the offline gate environment.
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
sympy = importlib.import_module("sympy")

F = importlib.import_module("formulas")
mirror = importlib.import_module("mirror").mirror

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -45  # largest relative difference of routes O and S
K_INVERSE = 256

GAMMAS = [1.4, 1.3, 1.1, 5.0 / 3.0, 1.001, 1.0 + 2.0**-20]
MACH = [
    0.0,
    1e-8,
    1e-3,
    0.1,
    0.5,
    0.9,
    1 - 2.0**-20,
    1.0,
    1 + 2.0**-20,
    1.001,
    1.5,
    2.0,
    3.0,
    5.0,
    10.0,
    100.0,
    1e4,
    1e8,
    1e20,
]
INV_MACH = [m for m in MACH if m <= 100.0]
INV_MACH_WIDE = [m for m in MACH if m <= 1e8]
M_OBL = [1.0, 1 + 2.0**-20, 1.05, 1.5, 2.0, 3.0, 5.0, 10.0, 100.0, 1e4]
BETA_FRACTIONS = [1e-3, 0.1, 0.3, 0.5, 0.7, 0.9, 0.999]
THETA_FRACTIONS = [0.0, 1e-3, 0.1, 0.5, 0.9, 0.999, 1 - 2.0**-16, 1.001]
TURN_FRACTIONS = [0.0, 1e-6, 0.1, 0.5, 0.9, 1.01]
PM_M1 = [1.0, 1.5, 2.0, 5.0, 10.0]
DEFAULTS = {
    "gamma": 1.4,
    "mach": 2.0,
    "beta": 1.0,
    "theta": 0.1,
    "ratio": 1.5,
    "value": 0.1,
    "nu": 0.5,
    "turn": 0.1,
    "mach2": 0.7,
}


def density_grid(values: list[float], density: int, phase: int) -> list[float]:
    """One slice of a grid with density times as many points, retaining the original slice.

    Extra points are spread over the original intervals; slices are paired across axes
    rather than forming a Cartesian product of all the enlarged grids.
    """
    if phase == 0 or len(values) < 2:
        return values
    ordered = sorted(values)
    intervals = len(ordered) - 1
    extra = len(ordered) * (density - 1)
    result = []
    for i in range((phase - 1) * len(ordered), phase * len(ordered)):
        interval = i % intervals
        count = (extra - 1 - interval) // intervals + 1
        fraction = (i // intervals + 1) / (count + 1)
        lo, hi = ordered[interval : interval + 2]
        value = (
            lo * (hi / lo) ** fraction if lo > 0 and hi / lo > 100 else lo + (hi - lo) * fraction
        )
        result.append(value)
    return sorted(result)


def parse_args(arguments: list[str] | None = None) -> argparse.Namespace:
    """Parse and validate the fixture destination and grid density."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--density", type=int, default=1)
    p.add_argument("--out", type=pathlib.Path)
    args = p.parse_args(arguments)
    if args.density < 1:
        p.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        p.error("--out is required when --density is greater than 1")
    args.out = FIX if args.out is None else args.out.resolve()
    destination, fixtures = args.out.resolve(), FIX.resolve()
    if args.density > 1 and (
        destination == fixtures
        or fixtures in destination.parents
        or destination in fixtures.parents
    ):
        p.error("dense output must be separate from tests/fixtures")
    return args


@dataclass
class Fn:
    """One public function of the plan."""

    name: str
    module: str
    args: list[tuple[str, str]]
    o: Callable[..., mp.mpf]
    s: Callable[..., mp.mpf] | None = None
    x: Callable[..., float] | None = None
    kind: str = "fwd"
    scale: str = "rel"
    terms: Callable[..., list[mp.mpf]] | None = None
    branch: str | None = None
    gamma: bool = True


# Exponent terms of the functions computed as exp(sum of terms): scale = |o| max(1, sum |t|).
def t_iso_p(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the isentropic pressure ratio."""
    return [g / (g - 1) * mp.log1p((g - 1) / 2 * m * m)]


def t_iso_rho(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the isentropic density ratio."""
    return [mp.log1p((g - 1) / 2 * m * m) / (g - 1)]


def t_iso_a(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the area ratio."""
    d = (g - 1) * (m * m - 1) / (g + 1)
    return [(g + 1) / (2 * (g - 1)) * mp.log1p(d), mp.log(m)]


def t_ns_p0(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the shock total pressure ratio."""
    a = 2 * (m * m - 1) / (2 + (g - 1) * m * m)
    b = 2 * g * (m * m - 1) / (g + 1)
    return [g / (g - 1) * mp.log1p(a), mp.log1p(b) / (g - 1)]


def t_pitot(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the pitot ratio."""
    qq = ((g - 1) * m * m + 2) / (4 * g * m * m - 2 * (g - 1))
    return [g / (g - 1) * mp.log1p((g - 1) * qq), mp.log((2 * g * m * m - (g - 1)) / (g + 1))]


def t_ray_p0(g: mp.mpf, m: mp.mpf) -> list[mp.mpf]:
    """Return the exponent terms of the Rayleigh total pressure ratio."""
    return [g / (g - 1) * mp.log1p((g - 1) * (m * m - 1) / (g + 1)), mp.log(F.ray_p(g, m))]


FUNCS = [
    Fn(
        "isentropic_temperature_ratio",
        "isentropic",
        [("mach", "ge0")],
        F.iso_t,
        s=F.iso_t_s,
        x=F.np_forward("isentropic_temperature_ratio"),
    ),
    Fn(
        "isentropic_pressure_ratio",
        "isentropic",
        [("mach", "ge0")],
        F.iso_p,
        s=F.iso_p_s,
        x=F.np_forward("isentropic_pressure_ratio"),
        scale="exp",
        terms=t_iso_p,
    ),
    Fn(
        "isentropic_density_ratio",
        "isentropic",
        [("mach", "ge0")],
        F.iso_rho,
        s=F.iso_rho_s,
        x=F.np_forward("isentropic_density_ratio"),
        scale="exp",
        terms=t_iso_rho,
    ),
    Fn(
        "isentropic_area_ratio",
        "isentropic",
        [("mach", "gt0")],
        F.iso_a,
        s=F.iso_a_s,
        x=F.np_forward("isentropic_area_ratio"),
        scale="exp",
        terms=t_iso_a,
    ),
    Fn(
        "normal_shock_mach",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_m2,
        s=F.ns_m2_s,
        x=F.np_forward("normal_shock_mach"),
    ),
    Fn(
        "normal_shock_pressure_ratio",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_p,
        s=F.ns_p_s,
        x=F.np_forward("normal_shock_pressure_ratio"),
    ),
    Fn(
        "normal_shock_density_ratio",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_rho,
        s=F.ns_rho_s,
        x=F.np_forward("normal_shock_density_ratio"),
    ),
    Fn(
        "normal_shock_temperature_ratio",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_t,
        s=F.ns_t_s,
        x=F.np_forward("normal_shock_temperature_ratio"),
    ),
    Fn(
        "normal_shock_total_pressure_ratio",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_p0,
        s=F.ns_p0_s,
        x=F.np_forward("normal_shock_total_pressure_ratio"),
        scale="exp",
        terms=t_ns_p0,
    ),
    Fn(
        "normal_shock_pitot_ratio",
        "normal_shock",
        [("mach", "ge1")],
        F.ns_pitot,
        s=F.ns_pitot_s,
        x=F.np_forward("normal_shock_pitot_ratio"),
        scale="exp",
        terms=t_pitot,
    ),
    Fn(
        "oblique_shock_deflection",
        "oblique",
        [("mach", "ge1"), ("beta", "beta")],
        F.obl_defl,
        s=F.obl_defl_s,
        x=F.np_forward("oblique_shock_deflection"),
        scale="mixed",
    ),
    Fn(
        "oblique_shock_downstream_mach",
        "oblique",
        [("mach", "ge1"), ("beta", "beta")],
        F.obl_m2,
        s=F.obl_m2_s,
        x=F.np_forward("oblique_shock_downstream_mach"),
        scale="mixed",
    ),
    Fn(
        "oblique_shock_max_deflection",
        "oblique",
        [("mach", "ge1")],
        F.obl_theta_max,
        s=F.obl_theta_max_s,
        x=F.np_forward("oblique_shock_max_deflection"),
    ),
    Fn(
        "oblique_shock_max_deflection_wave_angle",
        "oblique",
        [("mach", "ge1")],
        F.obl_beta_max,
        s=F.obl_beta_max_s,
        x=F.np_forward("oblique_shock_max_deflection_wave_angle"),
    ),
    Fn(
        "oblique_shock_sonic_wave_angle",
        "oblique",
        [("mach", "ge1")],
        F.obl_beta_sonic,
        s=F.obl_beta_sonic_s,
        x=F.np_forward("oblique_shock_sonic_wave_angle"),
    ),
    Fn(
        "oblique_shock_sonic_deflection",
        "oblique",
        [("mach", "ge1")],
        F.obl_theta_sonic,
        s=F.obl_theta_sonic_s,
        x=F.np_forward("oblique_shock_sonic_deflection"),
    ),
    Fn(
        "prandtl_meyer_angle",
        "prandtl_meyer",
        [("mach", "ge1")],
        F.pm_nu,
        s=F.pm_nu_s,
        x=F.np_forward("prandtl_meyer_angle"),
    ),
    Fn(
        "prandtl_meyer_max_angle",
        "prandtl_meyer",
        [],
        F.pm_nu_max,
        s=F.pm_nu_max_s,
        x=F.np_forward("prandtl_meyer_max_angle"),
    ),
    Fn(
        "mach_angle",
        "prandtl_meyer",
        [("mach", "ge1")],
        F.mach_angle,
        s=F.mach_angle_s,
        x=F.np_forward("mach_angle"),
        gamma=False,
    ),
    Fn(
        "fanno_temperature_ratio",
        "fanno",
        [("mach", "ge0")],
        F.fanno_t,
        s=F.fanno_t_s,
        x=F.np_forward("fanno_temperature_ratio"),
    ),
    Fn(
        "fanno_pressure_ratio",
        "fanno",
        [("mach", "gt0")],
        F.fanno_p,
        s=F.fanno_p_s,
        x=F.np_forward("fanno_pressure_ratio"),
    ),
    Fn(
        "fanno_density_ratio",
        "fanno",
        [("mach", "gt0")],
        F.fanno_rho,
        s=F.fanno_rho_s,
        x=F.np_forward("fanno_density_ratio"),
    ),
    Fn(
        "fanno_velocity_ratio",
        "fanno",
        [("mach", "ge0")],
        F.fanno_v,
        s=F.fanno_v_s,
        x=F.np_forward("fanno_velocity_ratio"),
    ),
    Fn(
        "fanno_total_pressure_ratio",
        "fanno",
        [("mach", "gt0")],
        F.fanno_p0,
        s=F.fanno_p0_s,
        x=F.np_forward("fanno_total_pressure_ratio"),
        scale="exp",
        terms=t_iso_a,
    ),
    Fn(
        "fanno_friction_parameter",
        "fanno",
        [("mach", "gt0")],
        F.fanno_fl,
        s=F.fanno_fl_s,
        x=F.np_forward("fanno_friction_parameter"),
    ),
    Fn(
        "rayleigh_pressure_ratio",
        "rayleigh",
        [("mach", "ge0")],
        F.ray_p,
        s=F.ray_p_s,
        x=F.np_forward("rayleigh_pressure_ratio"),
    ),
    Fn(
        "rayleigh_temperature_ratio",
        "rayleigh",
        [("mach", "ge0")],
        F.ray_t,
        s=F.ray_t_s,
        x=F.np_forward("rayleigh_temperature_ratio"),
    ),
    Fn(
        "rayleigh_density_ratio",
        "rayleigh",
        [("mach", "gt0")],
        F.ray_rho,
        s=F.ray_rho_s,
        x=F.np_forward("rayleigh_density_ratio"),
    ),
    Fn(
        "rayleigh_velocity_ratio",
        "rayleigh",
        [("mach", "ge0")],
        F.ray_v,
        s=F.ray_v_s,
        x=F.np_forward("rayleigh_velocity_ratio"),
    ),
    Fn(
        "rayleigh_total_temperature_ratio",
        "rayleigh",
        [("mach", "ge0")],
        F.ray_t0,
        s=F.ray_t0_s,
        x=F.np_forward("rayleigh_total_temperature_ratio"),
    ),
    Fn(
        "rayleigh_total_pressure_ratio",
        "rayleigh",
        [("mach", "ge0")],
        F.ray_p0,
        s=F.ray_p0_s,
        x=F.np_forward("rayleigh_total_pressure_ratio"),
        scale="exp",
        terms=t_ray_p0,
    ),
]
FWD = {f.name: f for f in FUNCS}


@dataclass
class Inv:
    """An inverse function: the Mach number (or wave angle) at which `of` has the value."""

    name: str
    module: str
    arg: str
    of: Callable[..., mp.mpf]
    o: Callable[..., mp.mpf]
    branches: list[str] | None
    machs: list[float]
    extra: list[float | str]
    br_limits: dict[
        str | None, tuple[float, float]
    ]  # branch -> (lo, hi) limits of the root, for route X


def iso_m_from_t(g: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Invert the isentropic temperature ratio."""
    if r < 1:
        msg = "ratio below 1"
        raise F.NoValue(msg)
    return mp.sqrt(2 * (r - 1) / (g - 1))


def area_inverse(g: mp.mpf, r: mp.mpf, branch: str | None) -> mp.mpf:
    """Invert the area ratio on the requested branch."""
    if r < 1:
        msg = "ratio below 1"
        raise F.NoValue(msg)
    if r == 1:
        return mp.mpf(1)
    if branch == "subsonic":
        return F.invert(lambda m: F.iso_a(g, m), r, mp.mpf("0.5"), mp.mpf(1), grow="down")
    return F.invert(lambda m: F.iso_a(g, m), r, mp.mpf(1), mp.mpf(2), grow="up")


def ns_from(
    fn: Fn,
    lo_value: int | Callable[[mp.mpf], mp.mpf],
    hi_value: Callable[[mp.mpf], mp.mpf] | None = None,
) -> Callable[..., mp.mpf]:
    """Build a normal-shock inverse with the given range limits."""

    def o(g: mp.mpf, r: mp.mpf, _branch: str | None = None) -> mp.mpf:
        lo_v = lo_value(g) if callable(lo_value) else lo_value
        if r < lo_v:
            msg = "ratio below the range"
            raise F.NoValue(msg)
        if hi_value is not None and r >= hi_value(g):
            msg = "ratio at or above the limit"
            raise F.NoValue(msg)
        if r == lo_v:
            return mp.mpf(1)
        return F.invert(lambda m: fn(g, m), r, mp.mpf(1), mp.mpf(2), grow="up")

    return o


def ns_from_m2(g: mp.mpf, m2: mp.mpf, _branch: str | None = None) -> mp.mpf:
    """Invert the downstream normal-shock Mach number."""
    lim = mp.sqrt((g - 1) / (2 * g))
    if m2 > 1 or m2 <= lim:
        msg = "downstream Mach outside its range"
        raise F.NoValue(msg)
    return mp.sqrt((2 + (g - 1) * m2 * m2) / (2 * g * m2 * m2 - (g - 1)))


def ns_from_p0(g: mp.mpf, r: mp.mpf, _branch: str | None = None) -> mp.mpf:
    """Invert the normal-shock total pressure ratio."""
    if r > 1 or r == 0:
        msg = "ratio outside (0, 1]"
        raise F.NoValue(msg)
    if r == 1:
        return mp.mpf(1)
    return F.invert(lambda m: F.ns_p0(g, m), r, mp.mpf(1), mp.mpf(2), grow="up")


def fanno_fl_inverse(g: mp.mpf, v: mp.mpf, branch: str | None) -> mp.mpf:
    """Invert the Fanno friction parameter on the requested branch."""
    if v == 0:
        return mp.mpf(1)
    if branch == "subsonic":
        return F.invert(lambda m: F.fanno_fl(g, m), v, mp.mpf("0.5"), mp.mpf(1), grow="down")
    lim = (g + 1) / (2 * g) * mp.log((g + 1) / (g - 1)) - 1 / g
    if v >= lim:
        msg = "friction parameter at or above the supersonic limit"
        raise F.NoValue(msg)
    return F.invert(lambda m: F.fanno_fl(g, m), v, mp.mpf(1), mp.mpf(2), grow="up")


def fanno_from_t(g: mp.mpf, r: mp.mpf, _branch: str | None = None) -> mp.mpf:
    """Invert the Fanno temperature ratio."""
    c = (g + 1) / 2
    if r == 0 or r > c:
        msg = "ratio outside (0, (gamma + 1) / 2]"
        raise F.NoValue(msg)
    return mp.sqrt(2 * (c / r - 1) / (g - 1))


def fanno_from_p(g: mp.mpf, r: mp.mpf, _branch: str | None = None) -> mp.mpf:
    """Invert the Fanno pressure ratio."""
    if r == 0:
        msg = "ratio 0"
        raise F.NoValue(msg)
    c = (g + 1) / 2
    x = 2 * c / (r * r + mp.sqrt(r**4 + 2 * (g - 1) * r * r * c))
    return mp.sqrt(x)


def ray_t0_inverse(g: mp.mpf, r: mp.mpf, branch: str | None) -> mp.mpf:
    """Invert the Rayleigh total temperature ratio on the requested branch."""
    if r > 1:
        msg = "ratio above 1"
        raise F.NoValue(msg)
    if r == 1:
        return mp.mpf(1)
    if branch == "subsonic":
        if r == 0:
            return mp.mpf(0)
        return F.invert(lambda m: F.ray_t0(g, m), r, mp.mpf(0), mp.mpf(1))
    if r <= (g * g - 1) / (g * g):
        msg = "ratio at or below the supersonic limit"
        raise F.NoValue(msg)
    return F.invert(lambda m: F.ray_t0(g, m), r, mp.mpf(1), mp.mpf(2), grow="up")


def ray_p0_inverse(g: mp.mpf, r: mp.mpf, branch: str | None) -> mp.mpf:
    """Invert the Rayleigh total pressure ratio on the requested branch."""
    if r < 1:
        msg = "ratio below 1"
        raise F.NoValue(msg)
    if r == 1:
        return mp.mpf(1)
    if branch == "subsonic":
        if r > F.ray_p0(g, mp.mpf(0)):
            msg = "ratio above the value at Mach 0"
            raise F.NoValue(msg)
        return F.invert(lambda m: F.ray_p0(g, m), r, mp.mpf(0), mp.mpf(1))
    return F.invert(lambda m: F.ray_p0(g, m), r, mp.mpf(1), mp.mpf(2), grow="up")


def ray_from_p(g: mp.mpf, r: mp.mpf, _branch: str | None = None) -> mp.mpf:
    """Invert the Rayleigh pressure ratio."""
    if r == 0 or r > g + 1:
        msg = "ratio outside (0, gamma + 1]"
        raise F.NoValue(msg)
    return mp.sqrt(((g + 1) / r - 1) / g)


SUB = (0.0, 1.0)
SUP = (1.0, float("inf"))
ALL = (0.0, float("inf"))
INVS = [
    Inv(
        "isentropic_mach_from_temperature_ratio",
        "isentropic_inverse",
        "ratio",
        F.iso_t,
        o=lambda g, r, _b=None: iso_m_from_t(g, r),
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={None: ALL},
    ),
    Inv(
        "isentropic_mach_from_pressure_ratio",
        "isentropic_inverse",
        "ratio",
        F.iso_p,
        o=lambda g, r, _b=None: (
            iso_m_from_t(g, r ** ((g - 1) / g)) if r >= 1 else iso_m_from_t(g, r)
        ),
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={None: ALL},
    ),
    Inv(
        "isentropic_mach_from_density_ratio",
        "isentropic_inverse",
        "ratio",
        F.iso_rho,
        o=lambda g, r, _b=None: iso_m_from_t(g, r ** (g - 1)) if r >= 1 else iso_m_from_t(g, r),
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={None: ALL},
    ),
    Inv(
        "isentropic_mach_from_area_ratio",
        "isentropic_inverse",
        "ratio",
        F.iso_a,
        o=area_inverse,
        branches=["subsonic", "supersonic"],
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={"subsonic": SUB, "supersonic": SUP},
    ),
    Inv(
        "normal_shock_mach_from_pressure_ratio",
        "normal_shock_inverse",
        "ratio",
        F.ns_p,
        o=ns_from(F.ns_p, 1),
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={None: SUP},
    ),
    Inv(
        "normal_shock_mach_from_density_ratio",
        "normal_shock_inverse",
        "ratio",
        F.ns_rho,
        o=ns_from(F.ns_rho, 1, lambda g: (g + 1) / (g - 1)),
        branches=None,
        machs=INV_MACH,
        extra=[0.5, "limit"],
        br_limits={None: SUP},
    ),
    Inv(
        "normal_shock_mach_from_temperature_ratio",
        "normal_shock_inverse",
        "ratio",
        F.ns_t,
        o=ns_from(F.ns_t, 1),
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={None: SUP},
    ),
    Inv(
        "normal_shock_mach_from_downstream_mach",
        "normal_shock_inverse",
        "mach2",
        F.ns_m2,
        o=ns_from_m2,
        branches=None,
        machs=INV_MACH,
        extra=[1.5, 0.0],
        br_limits={None: SUP},
    ),
    Inv(
        "normal_shock_mach_from_total_pressure_ratio",
        "normal_shock_inverse",
        "ratio",
        F.ns_p0,
        o=ns_from_p0,
        branches=None,
        machs=INV_MACH,
        extra=[1.5, 0.0],
        br_limits={None: SUP},
    ),
    Inv(
        "prandtl_meyer_mach",
        "prandtl_meyer",
        "nu",
        F.pm_nu,
        o=lambda g, v, _b=None: F.pm_mach(g, v),
        branches=None,
        machs=[m for m in MACH if m <= 1e4],
        extra=["numax"],
        br_limits={None: SUP},
    ),
    Inv(
        "fanno_mach_from_friction_parameter",
        "fanno_inverse",
        "value",
        F.fanno_fl,
        o=fanno_fl_inverse,
        branches=["subsonic", "supersonic"],
        machs=INV_MACH,
        extra=["limit"],
        br_limits={"subsonic": SUB, "supersonic": SUP},
    ),
    Inv(
        "fanno_mach_from_total_pressure_ratio",
        "fanno_inverse",
        "ratio",
        F.fanno_p0,
        o=area_inverse,
        branches=["subsonic", "supersonic"],
        machs=INV_MACH_WIDE,
        extra=[0.5],
        br_limits={"subsonic": SUB, "supersonic": SUP},
    ),
    Inv(
        "fanno_mach_from_temperature_ratio",
        "fanno_inverse",
        "ratio",
        F.fanno_t,
        o=fanno_from_t,
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.0, 2.0],
        br_limits={None: ALL},
    ),
    Inv(
        "fanno_mach_from_pressure_ratio",
        "fanno_inverse",
        "ratio",
        F.fanno_p,
        o=fanno_from_p,
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.0],
        br_limits={None: ALL},
    ),
    Inv(
        "rayleigh_mach_from_total_temperature_ratio",
        "rayleigh_inverse",
        "ratio",
        F.ray_t0,
        o=ray_t0_inverse,
        branches=["subsonic", "supersonic"],
        machs=INV_MACH,
        extra=[1.5, "limit"],
        br_limits={"subsonic": SUB, "supersonic": SUP},
    ),
    Inv(
        "rayleigh_mach_from_total_pressure_ratio",
        "rayleigh_inverse",
        "ratio",
        F.ray_p0,
        o=ray_p0_inverse,
        branches=["subsonic", "supersonic"],
        machs=INV_MACH_WIDE,
        extra=[0.5, "p0max"],
        br_limits={"subsonic": SUB, "supersonic": SUP},
    ),
    Inv(
        "rayleigh_mach_from_pressure_ratio",
        "rayleigh_inverse",
        "ratio",
        F.ray_p,
        o=ray_from_p,
        branches=None,
        machs=INV_MACH_WIDE,
        extra=[0.0, 3.0],
        br_limits={None: ALL},
    ),
]
INV_RULES = {
    "ratio": "ge0",
    "value": "ge0",
    "nu": "ge0",
    "mach2": "ge0",
    "turn": "ge0",
    "theta": "ge0",
}

COLUMNS = [
    "function",
    "gamma",
    "branch",
    "a1",
    "a2",
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "x",
    "mono",
]


class Typ:
    """Rounding and range parameters for one floating-point precision."""

    def __init__(self, D: Callable[..., float]) -> None:
        """Initialize the descriptor and its validation parameters."""
        self.D = D
        self.eps = float(np.finfo(D).eps)
        self.max = float(np.finfo(D).max)
        self.tiny = float(np.finfo(D).tiny)
        self.f32 = D is np.float32
        self.half_pi = float(D(np.pi / 2))

    def r(self, v: float) -> float:
        """Round the input to the type, returning an exact float64."""
        return float(self.D(v))


def text(v: float | mp.mpf | None) -> str:
    """Format a rounded value or the missing-value marker."""
    return "-" if v is None else repr(float(v))


def check_rule(rule: str, v: float, typ: Typ) -> bool:
    """Check one rounded input against its domain rule."""
    if not np.isfinite(v):
        return False
    if rule == "ge0":
        return v >= 0
    if rule == "gt0":
        return v > 0
    if rule == "ge1":
        return v >= 1
    if rule == "beta":
        return 0 < v <= typ.half_pi
    raise KeyError(rule)


def bad_values(rule: str) -> list[float]:
    """Return fixed invalid probes for one domain rule."""
    vals = [-1.0, float("nan"), float("inf")]
    if rule == "gt0":
        vals.append(0.0)
    if rule == "ge1":
        vals.append(0.5)
    if rule == "beta":
        vals += [0.0, 2.0]
    return vals


@dataclass
class Inputs:
    """Rounded inputs in public signature order."""

    name: str
    gamma: float | None
    branch: str | None
    a1: float | None
    a2: float | None


@dataclass
class RowResult:
    """Oracle value and replay metadata, or an expected error."""

    error: str | None = None
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    k: int | None = None
    x: float | None = None
    mono: str = "-"
    group: tuple[str, float | None] | None = None


@dataclass
class InverseRoutes:
    """Independent inverse validation routes and their search limits."""

    solve: Callable[[], mp.mpf]
    fwdf: tuple[Callable[[mp.mpf], mp.mpf], mp.mpf] | None
    x_fwd: Callable[[float], float] | None
    limits: tuple[float, float]
    x_target: float | None = None
    secant: bool = True


class Gen:
    """Generate independent oracle rows and their validation metadata."""

    def __init__(self, typ: Typ, density: int = 1) -> None:
        """Initialize the descriptor and its validation parameters."""
        self.typ = typ
        self.density = density
        self.phase = 0
        self.rows = []
        self.s_diff = mp.mpf(0)
        self.mirror_err = {}
        self.dropped = 0
        self.x_dropped = 0

    def grid(self, values: list[float]) -> list[float]:
        """Return the current slice of an input grid."""
        return density_grid(values, self.density, self.phase)

    # ---- one row -------------------------------------------------------------------
    def add(self, inputs: Inputs, result: RowResult) -> None:
        """Append a fixture row in signature argument order."""
        self.rows.append(
            {
                "function": inputs.name,
                "gamma": inputs.gamma,
                "branch": inputs.branch or "-",
                "a1": inputs.a1,
                "a2": inputs.a2,
                "error": result.error or "-",
                "o": result.o,
                "scale": result.scale,
                "k": result.k,
                "x": result.x,
                "mono": result.mono,
                "group": result.group,
            }
        )

    def value_or_error(self, o: mp.mpf) -> mp.mpf | str | None:
        """None (drop), 'NoValue' (outside the type) or the oracle value."""
        if o != 0 and abs(o) < self.typ.tiny:
            return None
        if abs(o) > self.typ.max:
            return "NoValue"
        return o

    def s_check(self, name: str, o: mp.mpf, s: mp.mpf, scale: mp.mpf) -> None:
        """Require agreement between independent arbitrary-precision routes."""
        d = abs(o - s) / max(abs(o), abs(scale), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{name}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)

    def bad_rows(
        self, fname: str, *, has_gamma: bool, args: list[tuple[str, str]], branch: str | None
    ) -> None:
        """InvalidInput rows: gamma first, then each argument in order."""
        if self.phase:
            return  # Invalid-input probes are fixed cases, not sampled grids.
        r = self.typ.r
        defaults = [r(DEFAULTS[a]) for a, _ in args]
        if has_gamma:
            for bg in [1.0, 0.5, float("nan"), float("inf")]:
                a = defaults + [None] * (2 - len(defaults))
                self.add(
                    Inputs(fname, bg, branch, a[0], a[1]), RowResult(error="InvalidInput:gamma")
                )
        for i, (an, rule) in enumerate(args):
            for bv in bad_values(rule):
                a = list(defaults)
                a[i] = bv
                a += [None] * (2 - len(a))
                self.add(
                    Inputs(fname, r(1.4) if has_gamma else None, branch, a[0], a[1]),
                    RowResult(error=f"InvalidInput:{an}"),
                )

    # ---- forward functions -----------------------------------------------------------
    def forward(
        self, fn: Fn, g: float | None, args: list[float]
    ) -> tuple[str | None, mp.mpf | None]:
        """One forward row at rounded inputs (g may be None)."""
        typ = self.typ
        for (an, rule), v in zip(fn.args, args, strict=False):
            if not check_rule(rule, v, typ):
                return ("InvalidInput:" + an, None)
        gm = mp.mpf(g) if g is not None else None
        am = [mp.mpf(v) for v in args]
        call = ([gm] if fn.gamma else []) + am
        try:
            o = fn.o(*call)
        except F.NoValue:
            return ("NoValue", None)
        return (None, o)

    def scale_of(self, fn: Fn, g: float | None, args: list[float], o: mp.mpf) -> mp.mpf:
        """Compute the conditioning scale using the stated relation method."""
        if fn.scale == "rel":
            return abs(o)
        if fn.scale == "exp":
            ts = fn.terms(mp.mpf(g), *[mp.mpf(v) for v in args])
            return abs(o) * max(1, sum(abs(t) for t in ts))
        if fn.scale == "mixed":
            gm = mp.mpf(g)
            am = [mp.mpf(v) for v in args]
            s = abs(o)
            for i in range(len(am)):

                def fi(t: mp.mpf, i: int = i) -> mp.mpf:
                    aa = list(am)
                    aa[i] = t
                    return (
                        fn.o(gm, *aa)
                        if fn.name != "oblique_shock_deflection"
                        else F.obl_defl(gm, aa[0], aa[1], strict=False)
                    )

                s += abs(am[i] * mp.diff(fi, am[i]))
            s += abs((gm - 1) * mp.diff(lambda t: fn.o(t, *am), gm))
            return s
        raise KeyError(fn.scale)

    def emit_forward(
        self, fn: Fn, g: float | None, args: list[float], group: tuple[str, float | None] | None
    ) -> None:
        """Validate and append a forward relation at rounded inputs."""
        typ = self.typ
        gr = typ.r(g) if g is not None else None
        ar = [typ.r(v) for v in args]
        err, o = self.forward(fn, gr, ar)
        a = ar + [None] * (2 - len(ar))
        if err:
            self.add(Inputs(fn.name, gr, None, a[0], a[1]), RowResult(error=err))
            return
        assert o is not None
        vo = self.value_or_error(o)
        if vo is None:
            self.dropped += 1
            return
        if vo == "NoValue":
            self.add(Inputs(fn.name, gr, None, a[0], a[1]), RowResult(error="NoValue"))
            return
        gm = mp.mpf(gr) if gr is not None else None
        call = ([gm] if fn.gamma else []) + [mp.mpf(v) for v in ar]
        scale = self.scale_of(fn, gr, ar, o)
        if fn.s is not None:
            self.s_check(fn.name, o, fn.s(*call), scale)
        # The float mirror of the stated method.
        mv = mirror(fn.name, typ.D, *(([gr] if fn.gamma else []) + ar))
        if not np.isfinite(mv):
            msg = f"{fn.name} {gr} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit = typ.eps * float(scale)
        e = (
            abs(float(mp.mpf(float(mv)) - o)) / unit
            if unit > 0
            else (0.0 if mv == 0 else float("inf"))
        )
        key = (fn.name, gr)
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)
        x = None
        if fn.x is not None:
            xv = fn.x(*(([gr] if fn.gamma else []) + ar))
            if np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * max(abs(float(o)), float(scale)):
                x = xv
            else:
                self.x_dropped += 1
        self.add(
            Inputs(fn.name, gr, None, a[0], a[1]), RowResult(o=o, scale=scale, x=x, group=group)
        )

    # ---- inverse functions -----------------------------------------------------------
    def inv_scale(self, fwdf: Callable[[mp.mpf], mp.mpf], o: mp.mpf, v: mp.mpf) -> mp.mpf:
        """Compute the inverse conditioning scale from forward derivatives."""
        v = mp.mpf(v)
        if v == 0:
            return abs(o)
        d1 = mp.diff(fwdf, o)
        cond = None
        if d1 != 0:
            cond = abs(v / d1)
        d2 = mp.diff(fwdf, o, 2)
        if d2 != 0:
            c2 = mp.sqrt(2 * abs(v) / (self.typ.eps * abs(d2)))
            cond = c2 if cond is None else min(cond, c2)
        return abs(o) + (cond if cond is not None else 0)

    def emit_inverse_row(self, inputs: Inputs, routes: InverseRoutes) -> None:
        """Solve an inverse at rounded inputs and check its independent routes."""
        name, g, branch, a1, a2 = (inputs.name, inputs.gamma, inputs.branch, inputs.a1, inputs.a2)
        solve, fwdf, x_fwd = routes.solve, routes.fwdf, routes.x_fwd
        limits, x_target, secant = routes.limits, routes.x_target, routes.secant
        try:
            o = solve()
        except F.NoValue:
            self.add(Inputs(name, g, branch, a1, a2), RowResult(error="NoValue"))
            return
        v = x_target if x_target is not None else (a2 if a2 is not None else a1)
        scale = abs(o) if fwdf is None else self.inv_scale(fwdf[0], o, fwdf[1])
        # Route S: residual of the forward function, and a secant from another start.
        if fwdf is not None and o != 0:
            f, vv = fwdf
            res = abs(f(o) - vv)
            if res > S_TOL * (abs(vv) + 1):
                msg = f"{name}: residual {res} at {g} {a1} {a2}"
                raise SystemExit(msg)
            d1 = mp.diff(f, o)
            if secant and abs(d1) > mp.mpf(10) ** -20 * (abs(vv) + 1) / abs(o):
                try:
                    s = F.secant_from(f, vv, o * (1 + mp.mpf(10) ** -8))
                except (ValueError, ZeroDivisionError) as e:
                    msg = f"{name}: route S failed at {g} {a1} {a2}: {e}"
                    raise SystemExit(msg) from e
                self.s_check(name, o, s, scale)
        x = None
        if x_fwd is not None:
            lo, hi = limits
            # np_brentq uses scipy's default full_output=False, so no result tuple.
            xv = cast("float | None", F.np_brentq(x_fwd, float(v), float(o), lo, hi))
            if xv is not None and abs(xv - float(o)) <= 1e-6 * float(scale):
                x = xv
            else:
                self.x_dropped += 1
        self.add(Inputs(name, g, branch, a1, a2), RowResult(o=o, scale=scale, k=K_INVERSE, x=x))

    def _inverse_extra(self, inv: Inv, gm: mp.mpf) -> list[float]:
        """Round fixed probes beyond an inverse relation domain."""
        typ = self.typ
        values = []
        for e in inv.extra:
            if e == "limit":
                lims = {
                    "normal_shock_mach_from_density_ratio": (gm + 1) / (gm - 1),
                    "fanno_mach_from_friction_parameter": (gm + 1)
                    / (2 * gm)
                    * mp.log((gm + 1) / (gm - 1))
                    - 1 / gm,
                    "rayleigh_mach_from_total_temperature_ratio": (gm * gm - 1) / (gm * gm),
                }
                values.append(
                    typ.r(
                        float(lims[inv.name])
                        * (1 - 1e-3 if "temperature" in inv.name else 1 + 1e-3)
                    )
                )
            elif e == "numax":
                values.append(typ.r(float(F.pm_nu_max(gm)) * 1.001))
            elif e == "p0max":
                values.append(typ.r(float(F.ray_p0(gm, mp.mpf(0))) * 1.001))
            else:
                values.append(typ.r(e))
        return values

    def _inverse_values(self, inv: Inv, gm: mp.mpf, br: str | None) -> list[float]:
        """Build rounded inverse targets and fixed out-of-range probes."""
        typ = self.typ
        values = []
        for m in self.grid(inv.machs):
            if (br == "subsonic" and m > 1) or (br == "supersonic" and m < 1):
                continue
            if inv.name.startswith("normal_shock") and m < 1:
                continue
            if inv.name == "prandtl_meyer_mach" and m < 1:
                continue
            if m == 0 and inv.name in (
                "isentropic_mach_from_area_ratio",
                "fanno_mach_from_friction_parameter",
                "fanno_mach_from_total_pressure_ratio",
                "fanno_mach_from_pressure_ratio",
            ):
                continue
            try:
                fv = inv.of(gm, mp.mpf(m))
            except (F.NoValue, ZeroDivisionError):
                continue
            if abs(fv) > typ.max or (fv != 0 and abs(fv) < typ.tiny):
                continue
            values.append(typ.r(float(fv)))
        values.extend(self._inverse_extra(inv, gm))
        return values

    def emit_inverse(self, inv: Inv) -> None:
        """Generate inverse rows and fixed invalid-input probes."""
        typ = self.typ
        nf = F.np_forward(FWD_NAME[inv.of]) if inv.of in FWD_NAME else None
        for g in self.grid(GAMMAS):
            gr = typ.r(g)
            gm = mp.mpf(gr)
            for br in inv.branches or [None]:
                lim = inv.br_limits[br]
                values = self._inverse_values(inv, gm, br)
                for v in values:
                    vm = mp.mpf(v)
                    self.emit_inverse_row(
                        Inputs(inv.name, gr, br, v, None),
                        InverseRoutes(
                            solve=partial(inv.o, gm, vm, br)
                            if inv.branches
                            else partial(inv.o, gm, vm),
                            fwdf=(partial(inv.of, gm), vm),
                            x_fwd=partial(nf, gr) if nf else None,
                            limits=lim,
                        ),
                    )
        self.bad_rows(
            inv.name,
            has_gamma=True,
            args=[(inv.arg, INV_RULES[inv.arg])],
            branch=inv.branches[0] if inv.branches else None,
        )

    # ---- the special grids -----------------------------------------------------------
    def _emit_oblique_waves(
        self, gamma: tuple[float, mp.mpf], mr: float, mu: mp.mpf, tmax: mp.mpf
    ) -> None:
        """Generate weak and strong wave-angle rows at one upstream state."""
        gr, gm = gamma
        typ = self.typ
        for f in self.grid(THETA_FRACTIONS):
            th = typ.r(float(tmax * f))
            thm = mp.mpf(th)
            mm = mp.mpf(mr)
            for br in ["weak", "strong"]:

                def chk(br: str = br, thm: mp.mpf = thm, mm: mp.mpf = mm) -> mp.mpf:
                    o = F.obl_wave(gm, mm, thm, br)
                    if thm != 0:
                        self.s_check(
                            "oblique_shock_wave_angle", o, F.obl_wave_s(gm, mm, thm, br), o
                        )
                    return o

                fw = (
                    (lambda b, mm=mm: F.obl_defl(gm, mm, b, strict=False), thm) if th != 0 else None
                )
                nf = F.np_forward("oblique_shock_deflection")
                assert nf is not None
                lims = (
                    (float(mu), float(F.obl_beta_max(gm, mp.mpf(mr))))
                    if br == "weak"
                    else (float(F.obl_beta_max(gm, mp.mpf(mr))), float(F.PI2))
                )
                self.emit_inverse_row(
                    Inputs("oblique_shock_wave_angle", gr, br, mr, th),
                    InverseRoutes(
                        solve=chk,
                        fwdf=fw,
                        x_fwd=lambda b, mr=mr, nf=nf: nf(gr, mr, b),
                        limits=lims,
                        secant=False,
                    ),
                )

    def emit_oblique(self) -> None:
        """Generate the special oblique-shock grids and branch probes."""
        typ = self.typ
        for g in self.grid(GAMMAS):
            gr = typ.r(g)
            gm = mp.mpf(gr)
            for m in self.grid(M_OBL):
                mr = typ.r(m)
                for name in [
                    "oblique_shock_max_deflection",
                    "oblique_shock_max_deflection_wave_angle",
                    "oblique_shock_sonic_wave_angle",
                    "oblique_shock_sonic_deflection",
                ]:
                    self.emit_forward(FWD[name], g, [m], None)
                if m < 1.01:
                    continue
                mu = F.mach_angle(mp.mpf(mr))
                for f in [*self.grid(BETA_FRACTIONS), -0.5]:
                    b = mu * (1 + f) if f < 0 else mu + f * (F.PI2 - mu)
                    for name in ["oblique_shock_deflection", "oblique_shock_downstream_mach"]:
                        self.emit_forward(FWD[name], g, [mr, float(b)], None)
                tmax = F.obl_theta_max(gm, mp.mpf(mr))
                self._emit_oblique_waves((gr, gm), mr, mu, tmax)
        for name in [
            "oblique_shock_max_deflection",
            "oblique_shock_max_deflection_wave_angle",
            "oblique_shock_sonic_wave_angle",
            "oblique_shock_sonic_deflection",
            "oblique_shock_deflection",
            "oblique_shock_downstream_mach",
        ]:
            self.bad_rows(name, has_gamma=True, args=FWD[name].args, branch=None)
        self.bad_rows(
            "oblique_shock_wave_angle",
            has_gamma=True,
            args=[("mach", "ge1"), ("theta", "ge0")],
            branch="weak",
        )

    def emit_expansion(self) -> None:
        """Generate expansion fan rows from turn fractions."""
        typ = self.typ
        nf = F.np_forward("prandtl_meyer_angle")
        assert nf is not None
        for g in self.grid(GAMMAS):
            gr = typ.r(g)
            gm = mp.mpf(gr)
            numax = F.pm_nu_max(gm)
            for m1 in self.grid(PM_M1):
                mr = typ.r(m1)
                nu1 = F.pm_nu(gm, mp.mpf(mr))
                for f in self.grid(TURN_FRACTIONS):
                    tr = typ.r(float((numax - nu1) * f))
                    tm = mp.mpf(tr)
                    self.emit_inverse_row(
                        Inputs("expansion_fan_mach", gr, None, mr, tr),
                        InverseRoutes(
                            solve=partial(F.expansion_mach, gm, mp.mpf(mr), tm),
                            fwdf=(partial(F.pm_nu, gm), nu1 + tm),
                            x_fwd=partial(nf, gr),
                            limits=(1.0, float("inf")),
                            x_target=float(nu1 + tm),
                        ),
                    )
        self.bad_rows(
            "expansion_fan_mach",
            has_gamma=True,
            args=[("mach", "ge1"), ("turn", "ge0")],
            branch=None,
        )

    # ---- everything ------------------------------------------------------------------
    def run(self) -> None:
        """Generate all grid slices and finish their bounds."""
        for phase in range(self.density):
            self.phase = phase
            self.run_slice()
        self.finish()

    def run_slice(self) -> None:
        """Generate one paired slice of every relation."""
        for fn in FUNCS:
            if fn.module == "oblique":
                continue
            if fn.name == "prandtl_meyer_max_angle":
                for g in self.grid(GAMMAS):
                    self.emit_forward(fn, g, [], None)
                self.bad_rows(fn.name, has_gamma=True, args=[], branch=None)
                continue
            gl = self.grid(GAMMAS) if fn.gamma else [None]
            for g in gl:
                for m in self.grid(MACH):
                    self.emit_forward(fn, g, [m], (fn.name, g))
            self.bad_rows(fn.name, has_gamma=fn.gamma, args=fn.args, branch=None)
        self.emit_oblique()
        for inv in INVS:
            self.emit_inverse(inv)
        self.emit_expansion()

    def finish(self) -> None:
        # k of the forward rows: per function and gamma, from the mirror.
        """Assign mirror bounds and monotonicity markers."""
        for r in self.rows:
            if r["o"] is not None and r["k"] is None:
                e = self.mirror_err[(r["function"], r["gamma"])]
                k = 16
                while k < 4 * e:
                    k *= 2
                r["k"] = k
        # mono: per group (one-argument forward functions), over the value rows.
        groups = {}
        for r in self.rows:
            if r["group"] is not None and r["o"] is not None:
                groups.setdefault(r["group"], []).append(r)
        for rs in groups.values():
            vals = [r["o"] for r in rs]
            if len(vals) < 3:
                continue
            up = all(b > a for a, b in itertools.pairwise(vals))
            down = all(b < a for a, b in itertools.pairwise(vals))
            if up or down:
                for r in rs:
                    r["mono"] = "up" if up else "down"


FWD_NAME = {}


def header(typ: Typ, gen: Gen, n_rows: int, args: argparse.Namespace) -> list[str]:
    """Build the reproducibility and tolerance documentation."""
    worst = {}
    for (name, g), e in gen.mirror_err.items():
        if e > worst.get(name, (0, None))[0]:
            worst[name] = (e, g)
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
            f"{platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; sympy "
            f"{sympy.__version__}; date {args.date}"
        ),
        (
            f"# file: {'f32' if typ.f32 else 'f64'} values of every function of the "
            f"plan; {n_rows} rows"
        ),
        (
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file "
            "are rounded to f32 and the oracle is "
            "computed at the rounded inputs; an oracle value is the nearest binary64 "
            "value; route O: mpmath 1.3.0 at 70 digits"
        ),
        (
            "# columns: function gamma branch a1 a2: the arguments in the order of the "
            "signature after gamma ('-': none; "
            "gamma '-' for mach_angle); branch: subsonic, supersonic, weak, strong or '-'"
        ),
        (
            "# error: '-' (a value), NoValue (the function must return Error::NoValue) "
            "or InvalidInput:<name> (Error::InvalidInput "
            "with that name); o: the oracle value ('-' for an error row); o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale. scale: |o| for most "
            "functions; |o| * max(1, sum of the sizes of the "
            "terms of the exponent) for the functions computed as exp(...) "
            "(isentropic_pressure_ratio, isentropic_density_ratio, "
            "isentropic_area_ratio, fanno_total_pressure_ratio, "
            "normal_shock_total_pressure_ratio, normal_shock_pitot_ratio, "
            "rayleigh_total_pressure_ratio); |o| + sum of |a * d o / d a| over the "
            "arguments a (and (gamma - 1) for gamma) for "
            "oblique_shock_deflection and oblique_shock_downstream_mach; for an "
            "inverse function (a root) |o| + min(|v / v'|, "
            "sqrt(2 |v| / (eps |v''|))) with v the value and v', v'' the derivatives "
            "of the forward function at o (|o| when v = 0)"
        ),
        (
            "# k: forward functions: the smallest power of two >= 4 * (largest error "
            "of the float mirror of the stated method "
            "in this type, tools/oracle/mirror.py, in units of eps * scale) per "
            "function and gamma, at least 16; inverse "
            f"functions: {K_INVERSE} (not measured)"
        ),
        (
            "# x (route X): numpy float64 of the textbook form (forward), or "
            "scipy.optimize.brentq in float64 on that form "
            "(inverse); '-': none, or dropped (farther than 1e-6 * scale from o); "
            "check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# mono (route P): up or down when the oracle rises or falls strictly with "
            "the Mach number over the value rows of the "
            "function and gamma; check: no step against it larger than 2 * k * eps * scale"
        ),
        f"# largest relative difference of routes O and S: {mp.nstr(gen.s_diff, 3)}",
        "# largest error of the float mirror per function (units of eps * scale; gamma): "
        + ", ".join(f"{n} {e:.1f} ({g})" for n, (e, g) in sorted(worst.items())),
        (
            f"# rows not written because the value is below the smallest normal "
            f"value of the type: {gen.dropped}; "
            f"x values dropped: {gen.x_dropped}"
        ),
    ]


def write(typ: Typ, args: argparse.Namespace) -> tuple[str, int]:
    """Generate and write one precision of fixture rows."""
    gen = Gen(typ, args.density)
    gen.run()
    out = []
    for r in gen.rows:
        o = r["o"]
        out.append(
            "\t".join(
                [
                    r["function"],
                    text(r["gamma"]),
                    r["branch"],
                    text(r["a1"]),
                    text(r["a2"]),
                    r["error"],
                    "-" if o is None else repr(float(o)),
                    "-" if o is None else mp.nstr(o, 30),
                    "-" if o is None else repr(float(r["scale"])),
                    "-" if o is None else str(r["k"]),
                    text(r["x"]),
                    r["mono"],
                ]
            )
        )
    name = "values_f32.tsv" if typ.f32 else "values.tsv"
    lines = [*header(typ, gen, len(out), args), "\t".join(COLUMNS), *out]
    if args.density > 1:
        lines.insert(
            2, f"# density: {args.density}; paired grid slices include all original inputs"
        )
    (args.out / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(
        f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; dropped "
        f"{gen.dropped}; x dropped {gen.x_dropped}"
    )
    return name, len(out)


def main() -> None:
    """Write both precisions and their source checksum manifest."""
    args = parse_args()
    for f in FUNCS:
        FWD_NAME[f.o] = f.name
    args.out.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), args), write(Typ(np.float32), args)]
    sources = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
    m = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data "
            "rows (0 for a source file). "
            "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
        )
    ]
    for name, n in files:
        path = f"tests/fixtures/{name}" if args.out == FIX else str(args.out / name)
        m.append(f"{hashlib.sha256((args.out / name).read_bytes()).hexdigest()}  {n}  {path}")
    m.extend(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in sources)
    (args.out / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
