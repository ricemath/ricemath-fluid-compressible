"""Reference derivatives of every `_u` function of the library, at 50 digits (mpmath).

The formulas are the gas-dynamics relations as the textbooks give them (the same formulas as in
`spec/`). The script does not read the Rust derivatives and does not call the crate. A derivative
of a forward function is taken by mpmath numerical differentiation of the formula. For an inverse
function the Mach number is found by a bracketing root search of the forward formula, and its
derivatives follow from the implicit-function theorem with the mpmath derivatives of the forward
formula. The maximum deflection uses the envelope theorem: the derivative at the maximum equals
the partial derivative at fixed wave angle.

Writes tests/data/uncertain_reference.tsv. Run from the repository root:
    python3 -I tools/oracle/uncertain_reference.py
Columns of part 1: function, branch, gamma, x, u_gamma, u_x, value, d_gamma, d_x, std_dev.
`x` is the Mach number of a forward function, the ratio or value of an inverse function. The
inputs are rounded to float64 first, so that the Rust test and this script use the same numbers.
Columns of part 2: function, regime, in0, in1, in2 (empty when absent), value, d0, d1, d2.
"""

import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath as mp
from formulas import pm_nu, ray_t

mp.mp.dps = 50

Num = Any
Formula = Callable[[Num, Num], Num]


def t_of(g: Num, m: Num) -> Num:
    """Total to static temperature ratio."""
    return 1 + (g - 1) / 2 * m * m


def c_of(g: Num) -> Num:
    """Return the constant (gamma + 1) / 2."""
    return (g + 1) / 2


FORWARD: dict[str, Formula] = {
    "isentropic_temperature_ratio": t_of,
    "isentropic_pressure_ratio": lambda g, m: t_of(g, m) ** (g / (g - 1)),
    "isentropic_density_ratio": lambda g, m: t_of(g, m) ** (1 / (g - 1)),
    "isentropic_area_ratio": lambda g, m: (
        (t_of(g, m) / c_of(g)) ** (c_of(g) / (g - 1)) / m
    ),
    "fanno_temperature_ratio": lambda g, m: c_of(g) / t_of(g, m),
    "fanno_pressure_ratio": lambda g, m: mp.sqrt(c_of(g) / t_of(g, m)) / m,
    "fanno_density_ratio": lambda g, m: mp.sqrt(t_of(g, m) / c_of(g)) / m,
    "fanno_velocity_ratio": lambda g, m: m * mp.sqrt(c_of(g) / t_of(g, m)),
    "fanno_total_pressure_ratio": lambda g, m: (
        (t_of(g, m) / c_of(g)) ** (c_of(g) / (g - 1)) / m
    ),
    "fanno_friction_parameter": lambda g, m: (
        (1 - m * m) / (g * m * m) + c_of(g) / g * mp.log(c_of(g) * m * m / t_of(g, m))
    ),
}

# inverse name -> (forward function, branches)
INVERSE: dict[str, tuple[str, list[str]]] = {
    "isentropic_mach_from_temperature_ratio": ("isentropic_temperature_ratio", ["-"]),
    "fanno_mach_from_friction_parameter": (
        "fanno_friction_parameter",
        ["sub", "super"],
    ),
    "fanno_mach_from_total_pressure_ratio": (
        "fanno_total_pressure_ratio",
        ["sub", "super"],
    ),
    "fanno_mach_from_temperature_ratio": ("fanno_temperature_ratio", ["-"]),
    "fanno_mach_from_pressure_ratio": ("fanno_pressure_ratio", ["-"]),
}

GAMMAS = [mp.mpf(1.4), mp.mpf(1.1), mp.mpf(5) / 3]
FORWARD_MACH = [0.3, 0.7, 2.0, 5.0]
INVERSE_MACH = {"sub": [0.4, 0.8], "super": [1.5, 3.0], "-": [0.4, 0.8, 1.5, 3.0]}
OUTPUT = Path("tests/data/uncertain_reference.tsv")
GAMMAS2 = [mp.mpf("1.4"), mp.mpf("1.2"), mp.mpf("1.67")]


def f64(x: float | Num) -> Num:
    """Round to float64, then widen."""
    return mp.mpf(float(x))


def partials(f: Formula, g: Num, m: Num) -> tuple[Num, Num]:
    """Partial derivatives of f with respect to gamma and to Mach."""
    return mp.diff(f, (g, m), (1, 0)), mp.diff(f, (g, m), (0, 1))


def solve(f: Formula, g: Num, target: Num, branch: str) -> Num:
    """Find the Mach number on a branch with a bracketing solver."""
    if branch == "sub":
        lo, hi = mp.mpf("1e-3"), mp.mpf(1)
    elif branch == "super":
        lo, hi = mp.mpf(1), mp.mpf(60)
    else:
        lo, hi = mp.mpf("1e-3"), mp.mpf(60)
    return mp.findroot(
        lambda m: f(g, m) - target,
        (lo, hi),
        solver="illinois",
        tol=mp.mpf("1e-45"),
        maxsteps=500,
    )


def row(name: str, branch: str, point: tuple[Num, ...], deriv: tuple[Num, Num]) -> str:
    """One tab-separated line. point is (gamma, x, u_gamma, u_x, value)."""
    g, x, ug, ux, value = point
    dg, dx = deriv
    sd = mp.sqrt((dg * ug) ** 2 + (dx * ux) ** 2)
    cells = [g, x, ug, ux, value, dg, dx, sd]
    texts: list[str] = [str(mp.nstr(v, 30, strip_zeros=False)) for v in cells]
    return "\t".join([name, branch, *texts])


def ns_m2(g: Num, m: Num) -> Num:
    """Mach number behind a normal shock."""
    return mp.sqrt(((g - 1) * m**2 + 2) / (2 * g * m**2 - (g - 1)))


def ns_p(g: Num, m: Num) -> Num:
    """Return the static pressure ratio over a normal shock."""
    return 1 + 2 * g / (g + 1) * (m**2 - 1)


def ns_rho(g: Num, m: Num) -> Num:
    """Density ratio over a normal shock."""
    return (g + 1) * m**2 / ((g - 1) * m**2 + 2)


def ns_t(g: Num, m: Num) -> Num:
    """Temperature ratio over a normal shock."""
    return ns_p(g, m) / ns_rho(g, m)


def ns_p0(g: Num, m: Num) -> Num:
    """Total pressure ratio over a normal shock."""
    return ns_rho(g, m) ** (g / (g - 1)) * ((g + 1) / (2 * g * m**2 - (g - 1))) ** (
        1 / (g - 1)
    )


def ns_pitot(g: Num, m: Num) -> Num:
    """Pitot pressure ratio behind a normal shock."""
    m2sq = ns_m2(g, m) ** 2
    return ns_p(g, m) * (1 + (g - 1) / 2 * m2sq) ** (g / (g - 1))


def iso_area(g: Num, m: Num) -> Num:
    """Isentropic area ratio."""
    return (1 / m) * (2 / (g + 1) * (1 + (g - 1) / 2 * m**2)) ** (
        (g + 1) / (2 * (g - 1))
    )


def inv_iso_density(g: Num, r: Num) -> Num:
    """Mach number from an isentropic density ratio."""
    return mp.sqrt(2 / (g - 1) * (r ** (g - 1) - 1))


def inv_ns_p(g: Num, r: Num) -> Num:
    """Upstream Mach number from the pressure ratio."""
    return mp.sqrt(1 + (g + 1) / (2 * g) * (r - 1))


def inv_ns_rho(g: Num, r: Num) -> Num:
    """Upstream Mach number from the density ratio."""
    return mp.sqrt(2 * r / ((g + 1) - (g - 1) * r))


def inv_ns_t(g: Num, r: Num) -> Num:
    """Upstream Mach number from the temperature ratio."""
    return mp.findroot(lambda m: ns_t(g, m) - r, mp.mpf("2.0") + r / 2)


def inv_ns_m2(g: Num, m2: Num) -> Num:
    """Upstream Mach number from the downstream Mach number."""
    return mp.sqrt((2 + (g - 1) * m2**2) / (2 * g * m2**2 - (g - 1)))


def inv_ns_p0(g: Num, r: Num) -> Num:
    """Upstream Mach number from the total pressure ratio."""
    return mp.findroot(lambda m: ns_p0(g, m) - r, mp.mpf("1.5"))


def inv_area(*, sup: bool) -> Formula:
    """Mach number from the area ratio on the supersonic or the subsonic branch."""

    def f(g: Num, r: Num) -> Num:
        br = (mp.mpf(1), mp.mpf(50)) if sup else (mp.mpf("0.001"), mp.mpf(1))
        return mp.findroot(
            lambda m: iso_area(g, m) - r,
            br,
            solver="illinois",
            tol=mp.mpf(10) ** -45,
            maxsteps=500,
        )

    return f


def theta(g: Num, m: Num, b: Num) -> Num:
    """Flow deflection of an oblique shock with wave angle b."""
    return mp.atan(
        2 / mp.tan(b) * (m**2 * mp.sin(b) ** 2 - 1) / (m**2 * (g + mp.cos(2 * b)) + 2)
    )


def ob_m2(g: Num, m: Num, b: Num) -> Num:
    """Downstream Mach number of an oblique shock."""
    mn2 = (m * mp.sin(b)) ** 2
    normal = mp.sqrt(((g - 1) * mn2 + 2) / (2 * g * mn2 - (g - 1)))
    return normal / mp.sin(b - theta(g, m, b))


def best_wave_angle(g: Num, m: Num) -> Num:
    """Wave angle of the maximum deflection."""
    start = max(
        (theta(g, m, mp.mpf(i) / 100), mp.mpf(i) / 100) for i in range(60, 157)
    )[1]
    return mp.findroot(lambda b: mp.diff(lambda x: theta(g, m, x), b), start)


def theta_max(g: Num, m: Num) -> Num:
    """Maximum flow deflection."""
    return theta(g, m, best_wave_angle(g, m))


def grad_max(g: Num, m: Num) -> list[Num]:
    """Envelope theorem: derivatives at fixed wave angle."""
    bs = best_wave_angle(g, m)
    return [
        mp.diff(lambda x: theta(x, m, bs), g),
        mp.diff(lambda x: theta(g, x, bs), m),
    ]


def row2(
    name: str,
    regime: str,
    f: Callable[..., Num],
    pts: list[tuple[Num, ...]],
    grads: Callable[..., list[Num]] | None = None,
) -> list[str]:
    """Tab-separated lines of one function at its test points."""
    out = []
    for p in pts:
        val = f(*p)
        if grads is None:
            gr = [
                mp.diff(
                    lambda x, i=i, p=p: f(
                        *[x if j == i else p[j] for j in range(len(p))]
                    ),
                    p[i],
                )
                for i in range(len(p))
            ]
        else:
            gr = grads(*p)
        cols = [name, regime, *[str(mp.nstr(x, 30)) for x in p], *[""] * (3 - len(p))]
        cols += [
            str(mp.nstr(val, 30)),
            *[str(mp.nstr(x, 30)) for x in gr],
            *[""] * (3 - len(gr)),
        ]
        out.append("\t".join(cols))
    return out


def pairs(*xs: str) -> list[tuple[Num, ...]]:
    """Points (gamma, ratio) over the gammas of part 2."""
    return [(g, mp.mpf(r)) for g in GAMMAS2 for r in xs]


def lines_part2() -> list[str]:
    """All rows of part 2."""
    lines: list[str] = []
    ms = [mp.mpf("1.5"), mp.mpf("3"), mp.mpf("8")]
    fw = [(g, m) for g in GAMMAS2 for m in ms]
    forward: list[tuple[str, Formula]] = [
        ("normal_shock_mach", ns_m2),
        ("normal_shock_pressure_ratio", ns_p),
        ("normal_shock_density_ratio", ns_rho),
        ("normal_shock_temperature_ratio", ns_t),
        ("normal_shock_total_pressure_ratio", ns_p0),
        ("normal_shock_pitot_ratio", ns_pitot),
    ]
    for name, f in forward:
        lines += row2(name, "", f, fw)
    lines += row2(
        "isentropic_mach_from_density_ratio", "", inv_iso_density, pairs("1.3", "2.5")
    )
    area = "isentropic_mach_from_area_ratio"
    lines += row2(area, "sub", inv_area(sup=False), pairs("1.3", "2.5"))
    lines += row2(area, "sup", inv_area(sup=True), pairs("1.3", "2.5"))
    inverse: list[tuple[str, Formula, tuple[str, str]]] = [
        ("normal_shock_mach_from_pressure_ratio", inv_ns_p, ("2", "9")),
        ("normal_shock_mach_from_density_ratio", inv_ns_rho, ("1.5", "3")),
        ("normal_shock_mach_from_temperature_ratio", inv_ns_t, ("1.5", "4")),
        ("normal_shock_mach_from_downstream_mach", inv_ns_m2, ("0.7", "0.9")),
        ("normal_shock_mach_from_total_pressure_ratio", inv_ns_p0, ("0.9", "0.5")),
    ]
    for name, f, xs in inverse:
        lines += row2(name, "", f, pairs(*xs))
    bs = [mp.mpf("0.7"), mp.mpf("1.0"), mp.mpf("1.4")]
    pts3 = [(g, m, b) for g in GAMMAS2 for m in (mp.mpf("2"), mp.mpf("4")) for b in bs]
    lines += row2("oblique_shock_deflection", "", theta, pts3)
    lines += row2("oblique_shock_downstream_mach", "", ob_m2, pts3)
    pts2 = [(g, m) for g in GAMMAS2 for m in (mp.mpf("1.5"), mp.mpf("3"))]
    lines += row2("oblique_shock_max_deflection", "", theta_max, pts2, grad_max)
    return lines


def ray_p(g: Num, m: Num) -> Num:
    """Rayleigh pressure ratio p/p*."""
    return (g + 1) / (1 + g * m * m)


def ray_rho(g: Num, m: Num) -> Num:
    """Rayleigh density ratio rho/rho*."""
    return (1 / (m * m) + g) / (g + 1)


def ray_v(g: Num, m: Num) -> Num:
    """Rayleigh velocity ratio V/V*."""
    return (g + 1) / (1 / (m * m) + g)


def pm_max(g: Num) -> Num:
    """Largest Prandtl-Meyer angle."""
    return mp.pi / 2 * (mp.sqrt((g + 1) / (g - 1)) - 1)


def pm_mach(g: Num, nu: Num) -> Num:
    """Mach number of a Prandtl-Meyer angle."""
    return mp.findroot(
        lambda m: pm_nu(g, m) - nu,
        (mp.mpf(1), mp.mpf(60)),
        solver="illinois",
        tol=mp.mpf(10) ** -45,
        maxsteps=500,
    )


def fan_mach(g: Num, m: Num, turn: Num) -> Num:
    """Mach number after an expansion turn."""
    return pm_mach(g, pm_nu(g, m) + turn)


def mu_angle(m: Num) -> Num:
    """Mach angle."""
    return mp.asin(1 / m)


def grad_implicit(g: Num, nu: Num) -> list[Num]:
    """Implicit derivatives of the Mach number of a Prandtl-Meyer angle."""
    m = pm_mach(g, nu)
    fg = mp.diff(lambda x: pm_nu(x, m), g)
    fm = mp.diff(lambda x: pm_nu(g, x), m)
    return [-fg / fm, 1 / fm]


def grad_fan(g: Num, m: Num, turn: Num) -> list[Num]:
    """Implicit derivatives of the Mach number after an expansion turn."""
    m2 = fan_mach(g, m, turn)
    f1g = mp.diff(lambda x: pm_nu(x, m), g)
    f2g = mp.diff(lambda x: pm_nu(x, m2), g)
    f1m = mp.diff(lambda x: pm_nu(g, x), m)
    f2m = mp.diff(lambda x: pm_nu(g, x), m2)
    return [(f1g - f2g) / f2m, f1m / f2m, 1 / f2m]


def lines_part3() -> list[str]:
    """All rows of part 3 (Rayleigh and Prandtl-Meyer)."""
    lines: list[str] = []
    ms = [mp.mpf("0.4"), mp.mpf("1.5"), mp.mpf("3")]
    fw = [(g, m) for g in GAMMAS2 for m in ms]
    for name, f in (
        ("rayleigh_pressure_ratio", ray_p),
        ("rayleigh_temperature_ratio", ray_t),
        ("rayleigh_density_ratio", ray_rho),
        ("rayleigh_velocity_ratio", ray_v),
    ):
        lines += row2(name, "", f, fw)
    mach_pts = [(g, mp.mpf(m)) for g in GAMMAS2 for m in ("1.05", "1.2", "2", "5")]
    lines += row2("prandtl_meyer_angle", "", pm_nu, mach_pts)
    lines += row2("prandtl_meyer_max_angle", "", pm_max, [(g,) for g in GAMMAS2])
    nu_pts = [(g, mp.mpf(n)) for g in GAMMAS2 for n in ("0.05", "0.3", "0.8")]
    lines += row2("prandtl_meyer_mach", "", pm_mach, nu_pts, grad_implicit)
    fan_pts = [
        (g, mp.mpf(m), mp.mpf(t))
        for g in GAMMAS2
        for m in ("1.2", "2")
        for t in ("0.05", "0.2")
    ]
    lines += row2("expansion_fan_mach", "", fan_mach, fan_pts, grad_fan)
    lines += row2(
        "mach_angle", "", mu_angle, [(mp.mpf(m),) for m in ("1.05", "1.5", "2", "6")]
    )
    return lines


def beta_star(g: Num, m: Num) -> Num:
    """Wave angle of the maximum deflection."""
    return best_wave_angle(g, m)


def beta_sonic(g: Num, m: Num) -> Num:
    """Wave angle at which the Mach number behind the shock is 1."""
    hi = mp.pi / 2 - mp.mpf(10) ** -30
    return mp.findroot(
        lambda b: ob_m2(g, m, b) - 1,
        (best_wave_angle(g, m), hi),
        solver="illinois",
        tol=mp.mpf(10) ** -45,
        maxsteps=500,
    )


def theta_sonic(g: Num, m: Num) -> Num:
    """Deflection at the sonic wave angle."""
    return theta(g, m, beta_sonic(g, m))


def grad_beta_star(g: Num, m: Num) -> list[Num]:
    """Implicit derivatives of the wave angle of the maximum deflection (theta_beta = 0)."""
    b = best_wave_angle(g, m)
    tbb = mp.diff(lambda x: theta(g, m, x), b, 2)
    return [
        -mp.diff(lambda x, y: theta(x, m, y), (g, b), (1, 1)) / tbb,
        -mp.diff(lambda x, y: theta(g, x, y), (m, b), (1, 1)) / tbb,
    ]


def grad_beta_sonic(g: Num, m: Num) -> list[Num]:
    """Implicit derivatives of the sonic wave angle (M2 = 1)."""
    b = beta_sonic(g, m)
    fb = mp.diff(lambda x: ob_m2(g, m, x), b)
    return [
        -mp.diff(lambda x: ob_m2(x, m, b), g) / fb,
        -mp.diff(lambda x: ob_m2(g, x, b), m) / fb,
    ]


def grad_theta_sonic(g: Num, m: Num) -> list[Num]:
    """Total derivatives of the deflection at the sonic wave angle."""
    b = beta_sonic(g, m)
    gb = grad_beta_sonic(g, m)
    tb = mp.diff(lambda x: theta(g, m, x), b)
    return [
        mp.diff(lambda x: theta(x, m, b), g) + tb * gb[0],
        mp.diff(lambda x: theta(g, x, b), m) + tb * gb[1],
    ]


def wave_root(g: Num, m: Num, th: Num, *, strong: bool) -> Num:
    """Wave angle of a deflection on the weak or the strong branch."""
    bs = best_wave_angle(g, m)
    lo, hi = (bs, mp.pi / 2) if strong else (mp.asin(1 / m), bs)
    return mp.findroot(
        lambda b: theta(g, m, b) - th,
        (lo, hi),
        solver="illinois",
        tol=mp.mpf(10) ** -45,
        maxsteps=500,
    )


def wave_grad(*, strong: bool) -> Callable[..., list[Num]]:
    """Implicit derivatives of the wave angle for a deflection."""

    def f(g: Num, m: Num, th: Num) -> list[Num]:
        b = wave_root(g, m, th, strong=strong)
        tb = mp.diff(lambda x: theta(g, m, x), b)
        return [
            -mp.diff(lambda x: theta(x, m, b), g) / tb,
            -mp.diff(lambda x: theta(g, x, b), m) / tb,
            1 / tb,
        ]

    return f


def lines_part3b() -> list[str]:
    """Rows of the oblique shock critical-angle functions and the wave angle."""
    lines: list[str] = []
    pts = [(g, m) for g in GAMMAS2 for m in (mp.mpf("1.5"), mp.mpf("3"))]
    lines += row2(
        "oblique_shock_max_deflection_wave_angle", "", beta_star, pts, grad_beta_star
    )
    lines += row2(
        "oblique_shock_sonic_wave_angle", "", beta_sonic, pts, grad_beta_sonic
    )
    lines += row2(
        "oblique_shock_sonic_deflection", "", theta_sonic, pts, grad_theta_sonic
    )
    wp = [
        (g, m, mp.mpf(t))
        for g in GAMMAS2
        for m in (mp.mpf("2"), mp.mpf("4"))
        for t in ("0.1", "0.2")
    ]
    lines += row2(
        "oblique_shock_wave_angle",
        "weak",
        lambda *a: wave_root(*a, strong=False),
        wp,
        wave_grad(strong=False),
    )
    lines += row2(
        "oblique_shock_wave_angle",
        "strong",
        lambda *a: wave_root(*a, strong=True),
        wp,
        wave_grad(strong=True),
    )
    return lines

# ---------------------------------------------------------------- conical shock (Taylor-Maccoll)

ODE_DPS = 22  # digits of the ODE solutions; the derivatives use a central difference of step 1e-7
STEP = mp.mpf("1e-7")


def tm_surface(g: Num, m: Num, b: Num) -> list[Num]:
    """[cone angle, surface Mach, surface pressure ratio] of the Taylor-Maccoll flow.

    The ODE is solved from the shock to the surface (Vt = 0) with a Taylor-series solver,
    at ODE_DPS digits. The variable is s = b - polar angle.
    """
    with mp.workdps(ODE_DPS):
        a = (g - 1) / 2
        defl = theta(g, m, b)
        behind = ob_m2(g, m, b)
        speed = mp.sqrt(1 / (1 + 1 / (a * behind**2)))
        y0 = [speed * mp.cos(b - defl), -speed * mp.sin(b - defl)]

        def rhs(s: Num, y: list[Num]) -> list[Num]:
            vr, vt = y
            c = a * (1 - vr**2 - vt**2)
            cot = mp.cot(b - s)
            dvt = (vt**2 * vr - c * (2 * vr + vt * cot)) / (c - vt**2)
            return [-vt, -dvt]

        sol = mp.odefun(rhs, 0, y0, tol=mp.mpf(10) ** -(ODE_DPS - 4))
        # Bracket the first zero of Vt on a coarse grid, then refine it.
        prev = mp.mpf(0)
        hi = None
        for k in range(1, 120):
            cur = b * k / 120
            if sol(cur)[1] >= 0:
                hi = cur
                break
            prev = cur
        if hi is None:
            msg = "no cone surface"
            raise ValueError(msg)
        root = mp.findroot(
            lambda s: sol(s)[1],
            (prev, hi),
            solver="anderson",
            tol=mp.mpf(10) ** -(ODE_DPS - 4),
        )
        vr = sol(root)[0]
        mc = mp.sqrt(vr**2 / (a * (1 - vr**2)))
        mn = m * mp.sin(b)
        jump = 1 + 2 * g / (g + 1) * (mn**2 - 1)

        def pr(x: Num) -> Num:
            return (1 + a * x**2) ** (g / (g - 1))

        return [b - root, mc, jump * pr(behind) / pr(mc)]


def tm_grad(g: Num, m: Num, b: Num) -> list[list[Num]]:
    """Return derivatives of the three outputs in (gamma, M, beta), central difference."""
    out: list[list[Num]] = [[], [], []]
    x = [g, m, b]
    with mp.workdps(ODE_DPS):
        for i in range(3):
            vals = []
            for k in (-1, 1):
                y = x.copy()
                y[i] = x[i] + k * STEP
                vals.append(tm_surface(*y))
            for o in range(3):
                d = (vals[1][o] - vals[0][o]) / (2 * STEP)
                out[o].append(d)
    return out


def lines_conical() -> list[str]:
    """Rows of the three conical shock functions.

    The wave-angle rows use the forward solution: for a chosen wave angle b0 the cone angle
    theta is the forward result, the wave angle for theta is b0 and its derivatives are the
    implicit ones, -theta_x / theta_b and 1 / theta_b.
    """
    tags = ["cone_angle", "surface_mach", "surface_pressure_ratio"]
    lines: list[str] = []
    pts = [
        (mp.mpf("1.4"), mp.mpf("2"), mp.mpf("0.7")),
        (mp.mpf("1.4"), mp.mpf("3"), mp.mpf("0.5")),
        (mp.mpf("1.2"), mp.mpf("2.5"), mp.mpf("0.9")),
        (mp.mpf("1.67"), mp.mpf("4"), mp.mpf("0.4")),
    ]
    for p in pts:
        vals = tm_surface(*p)
        grads = tm_grad(*p)
        for k, tag in enumerate(tags):
            cols = ["conical_shock_flow_taylor_maccoll", tag, *[str(mp.nstr(x, 30)) for x in p]]
            cols += [str(mp.nstr(vals[k], 30)), *[str(mp.nstr(x, 30)) for x in grads[k]]]
            lines.append("\t".join(cols))
        cone, cg = vals[0], grads[0]
        tb = cg[2]
        cols = [
            "conical_shock_wave_angle_taylor_maccoll",
            "weak",
            str(mp.nstr(p[0], 30)),
            str(mp.nstr(p[1], 30)),
            str(mp.nstr(cone, 30)),
        ]
        slopes = (-cg[0] / tb, -cg[1] / tb, 1 / tb)
        cols += [str(mp.nstr(p[2], 30)), *[str(mp.nstr(x, 30)) for x in slopes]]
        lines.append("\t".join(cols))
    # Largest cone angle: the partial derivatives at the peak wave angle (envelope theorem).
    for g, m in ((mp.mpf("1.4"), mp.mpf("2")),):
        lo, hi = mp.asin(1 / m) + mp.mpf("0.02"), mp.pi / 2 - mp.mpf("0.02")
        ratio = (mp.sqrt(5) - 1) / 2
        for _ in range(22):
            left, right = hi - ratio * (hi - lo), lo + ratio * (hi - lo)
            fl = tm_surface(g, m, left)[0] if _ok(g, m, left) else mp.mpf(0)
            fr = tm_surface(g, m, right)[0] if _ok(g, m, right) else mp.mpf(0)
            if fl < fr:
                lo = left
            else:
                hi = right
        bstar = (lo + hi) / 2
        with mp.workdps(ODE_DPS):
            for _ in range(3):
                h = mp.mpf("1e-5")
                d1 = (tm_surface(g, m, bstar + h)[0] - tm_surface(g, m, bstar - h)[0]) / (2 * h)
                up = tm_surface(g, m, bstar + h)[0]
                mid = tm_surface(g, m, bstar)[0]
                down = tm_surface(g, m, bstar - h)[0]
                d2 = (up - 2 * mid + down) / h**2
                bstar -= d1 / d2
        val = tm_surface(g, m, bstar)[0]
        gr = tm_grad(g, m, bstar)[0]
        cols = [
            "conical_shock_max_cone_angle_taylor_maccoll",
            "",
            str(mp.nstr(g, 30)),
            str(mp.nstr(m, 30)),
            "",
            str(mp.nstr(val, 30)),
            str(mp.nstr(gr[0], 30)),
            str(mp.nstr(gr[1], 30)),
            "",
        ]
        lines.append("\t".join(cols))
    return lines


def ray_tt(g: Num, m: Num) -> Num:
    """Rayleigh total temperature ratio T0/T0*."""
    return 2 * (g + 1) * m**2 * (1 + (g - 1) / 2 * m**2) / (1 + g * m**2) ** 2


def ray_pt(g: Num, m: Num) -> Num:
    """Rayleigh total pressure ratio p0/p0*."""
    return (g + 1) / (1 + g * m**2) * ((2 + (g - 1) * m**2) / (g + 1)) ** (g / (g - 1))


def inverse_of(f: Formula, sup: bool) -> Callable[..., Num]:
    """The Mach number of a forward formula on a branch, by a bracketing root search."""
    lo, hi = (mp.mpf(1), mp.mpf(60)) if sup else (mp.mpf("1e-6"), mp.mpf(1))

    def inv(g: Num, r: Num) -> Num:
        return mp.findroot(
            lambda m: f(g, m) - r,
            (lo, hi),
            solver="illinois",
            tol=mp.mpf(10) ** -45,
            maxsteps=500,
        )

    return inv


def end_wall(g: Num, m: Num) -> Num:
    """Pressure ratio p5/p2 of a shock reflected from a closed end."""
    r = 1 + 2 * g / (g + 1) * (m**2 - 1)
    return ((3 * g - 1) * r - (g - 1)) / ((g - 1) * r + g + 1)


def polar_loss(g: Num, m: Num, b: Num) -> Num:
    """One minus the inverse density ratio of the normal component."""
    mn2 = (m * mp.sin(b)) ** 2
    return 1 - ((g - 1) * mn2 + 2) / ((g + 1) * mn2)


def polar_u(g: Num, m: Num, b: Num) -> Num:
    """First value of the shock polar velocity pair."""
    return 1 - polar_loss(g, m, b) * mp.sin(b) ** 2


def polar_v(g: Num, m: Num, b: Num) -> Num:
    """Second value of the shock polar velocity pair."""
    return polar_loss(g, m, b) * mp.sin(b) * mp.cos(b)


def normal_p(g: Num, mn: Num) -> Num:
    """Static pressure ratio of a normal shock."""
    return 1 + 2 * g / (g + 1) * (mn**2 - 1)


def polar_p(g: Num, m: Num, b: Num) -> Num:
    """Pressure ratio of the shock polar."""
    return normal_p(g, m * mp.sin(b))


def refl_beta2(g: Num, m: Num, b: Num) -> Num:
    """Wave angle of the reflected shock (weak branch)."""
    d = theta(g, m, b)
    m2 = ob_m2(g, m, b)
    mu = mp.asin(1 / m2)
    bmax = best_wave_angle(g, m2)
    return mp.findroot(
        lambda x: theta(g, m2, x) - d,
        (mu + mp.mpf("1e-9"), bmax),
        solver="illinois",
        tol=mp.mpf(10) ** -45,
        maxsteps=500,
    )


def refl_outputs() -> list[Callable[..., Num]]:
    """The six outputs of a regular reflection on the weak branch."""
    return [
        theta,
        ob_m2,
        refl_beta2,
        lambda g, m, b: refl_beta2(g, m, b) - theta(g, m, b),
        lambda g, m, b: ob_m2(g, ob_m2(g, m, b), refl_beta2(g, m, b)),
        lambda g, m, b: polar_p(g, m, b)
        * normal_p(g, ob_m2(g, m, b) * mp.sin(refl_beta2(g, m, b))),
    ]


def vib_cp(g: Num, th: Num, t: Num) -> Num:
    """cp/R of the gas with one vibration mode."""
    x = th / t
    return g / (g - 1) + x**2 * mp.exp(x) / (mp.exp(x) - 1) ** 2


def vib_h(g: Num, th: Num, t: Num) -> Num:
    """h/R of the gas with one vibration mode."""
    return g / (g - 1) * t + th / (mp.exp(th / t) - 1)


def vib_s(g: Num, th: Num, t: Num) -> Num:
    """Temperature part of s/R."""
    x = th / t
    return g / (g - 1) * mp.log(t) + x / (mp.exp(x) - 1) - mp.log(1 - mp.exp(-x))


def vib_gamma(g: Num, th: Num, t: Num) -> Num:
    """Ratio of specific heats of the vibrating gas."""
    c = vib_cp(g, th, t)
    return c / (c - 1)


def vib_mach(g: Num, th: Num, t0: Num, t: Num) -> Num:
    """Mach number from the total and the static temperature."""
    drop = vib_h(g, th, t0) - vib_h(g, th, t)
    return mp.sqrt(2 * drop / (vib_gamma(g, th, t) * t))


def vib_pr(g: Num, th: Num, t0: Num, t: Num) -> Num:
    """Isentropic pressure ratio."""
    return mp.exp(vib_s(g, th, t0) - vib_s(g, th, t))


def vib_shock_e(g: Num, th: Num, m: Num, t: Num) -> Num:
    """The velocity ratio u2/u1 of the vibrating gas shock."""
    ge = vib_gamma(g, th, t)
    speed = ge * m**2

    def res(e: Num) -> Num:
        tt = (1 + speed * (1 - e)) * e
        return vib_h(g, th, t * tt) - vib_h(g, th, t) - speed * t * (1 - e) * (1 + e) / 2

    e0 = ((ge - 1) * m**2 + 2) / ((ge + 1) * m**2)
    return mp.findroot(res, e0, tol=mp.mpf(10) ** -40, maxsteps=200)


def vib_shock_p(g: Num, th: Num, m: Num, t: Num) -> Num:
    """Pressure ratio of the vibrating gas shock."""
    return 1 + vib_gamma(g, th, t) * m**2 * (1 - vib_shock_e(g, th, m, t))


def vib_shock_rho(g: Num, th: Num, m: Num, t: Num) -> Num:
    """Density ratio of the vibrating gas shock."""
    return 1 / vib_shock_e(g, th, m, t)


def vib_shock_t(g: Num, th: Num, m: Num, t: Num) -> Num:
    """Temperature ratio of the vibrating gas shock."""
    return vib_shock_p(g, th, m, t) * vib_shock_e(g, th, m, t)


def gen_rows(
    name: str, regime: str, f: Callable[..., Num], pts: list[tuple[Num, ...]]
) -> list[str]:
    """Rows `name, regime, inputs, value, derivatives` (no padding) of part 4."""
    out = []
    for p in pts:
        gr = [
            mp.diff(
                lambda x, i=i, p=p: f(*[x if j == i else p[j] for j in range(len(p))]),
                p[i],
            )
            for i in range(len(p))
        ]
        cells = [*p, f(*p), *gr]
        out.append("\t".join([name, regime, *[str(mp.nstr(x, 30)) for x in cells]]))
    return out


def inverse_rows(
    name: str, regime: str, f: Formula, sup: bool, ms: tuple[str, ...]
) -> list[str]:
    """Rows of an inverse function: inputs (gamma, ratio), Mach number, implicit derivatives."""
    inv = inverse_of(f, sup)
    out = []
    for g in GAMMAS2:
        for m0 in ms:
            r = f64(f(g, mp.mpf(m0)))
            m = inv(g, r)
            fg = mp.diff(lambda x, m=m: f(x, m), g)
            fm = mp.diff(lambda x, g=g: f(g, x), m)
            cells = [g, r, m, -fg / fm, 1 / fm]
            out.append("\t".join([name, regime, *[str(mp.nstr(x, 30)) for x in cells]]))
    return out


def lines_part4() -> list[str]:
    """All rows of part 4 (Rayleigh totals and inverses, reflection, polar, vibrational)."""
    lines: list[str] = []
    ms = [mp.mpf(m) for m in ("0.4", "0.8", "1.5", "3")]
    fw = [(g, m) for g in GAMMAS2 for m in ms]
    lines += gen_rows("rayleigh_total_temperature_ratio", "", ray_tt, fw)
    lines += gen_rows("rayleigh_total_pressure_ratio", "", ray_pt, fw)
    name = "rayleigh_mach_from_total_temperature_ratio"
    lines += inverse_rows(name, "sub", ray_tt, False, ("0.4", "0.8"))
    lines += inverse_rows(name, "super", ray_tt, True, ("1.5", "3"))
    name = "rayleigh_mach_from_total_pressure_ratio"
    lines += inverse_rows(name, "sub", ray_pt, False, ("0.4", "0.8"))
    lines += inverse_rows(name, "super", ray_pt, True, ("1.5", "3"))
    name = "rayleigh_mach_from_pressure_ratio"
    lines += inverse_rows(name, "", ray_p, False, ("0.4", "0.8"))
    ew = [(g, mp.mpf(m)) for g in GAMMAS2 for m in ("1.2", "2", "5")]
    lines += gen_rows("end_wall_reflected_shock_pressure_ratio", "", end_wall, ew)
    pol = [
        (g, mp.mpf(m), mp.mpf(b))
        for g in GAMMAS2
        for m in ("2", "4")
        for b in ("0.9", "1.2")
    ]
    lines += gen_rows("shock_polar_velocity:u", "", polar_u, pol)
    lines += gen_rows("shock_polar_velocity:v", "", polar_v, pol)
    lines += gen_rows("shock_polar_pressure:deflection", "", theta, pol)
    lines += gen_rows("shock_polar_pressure:pressure_ratio", "", polar_p, pol)
    rpts = [
        (g, mp.mpf(m), mp.mpf(b))
        for g in GAMMAS2
        for m, b in (("3", "0.65"), ("4", "0.5"))
    ]
    outs = (
        "deflection",
        "intermediate_mach",
        "reflected_wave_angle",
        "wall_angle",
        "downstream_mach",
        "pressure_ratio",
    )
    for nm, f in zip(outs, refl_outputs(), strict=True):
        lines += gen_rows(f"oblique_shock_regular_reflection:{nm}", "weak", f, rpts)
    vp = [
        (mp.mpf(g), mp.mpf(th), mp.mpf(t))
        for g in ("1.4", "1.3")
        for th in ("3000", "2200")
        for t in ("300", "1000")
    ]
    lines += gen_rows("vibrational_gamma", "", vib_gamma, vp)
    vs = [
        (mp.mpf(g), mp.mpf(th), mp.mpf(t0), mp.mpf(t))
        for g in ("1.4", "1.3")
        for th in ("3000", "2200")
        for t0, t in (("600", "300"), ("2000", "1000"))
    ]
    lines += gen_rows("vibrational_isentropic_mach", "", vib_mach, vs)
    lines += gen_rows("vibrational_isentropic_pressure_ratio", "", vib_pr, vs)
    vq = [
        (mp.mpf(g), mp.mpf(th), mp.mpf(m), mp.mpf(t))
        for g in ("1.4", "1.3")
        for th in ("3000", "2200")
        for m, t in (("3", "300"), ("5", "1000"))
    ]
    lines += gen_rows("vibrational_normal_shock:pressure_ratio", "", vib_shock_p, vq)
    lines += gen_rows("vibrational_normal_shock:density_ratio", "", vib_shock_rho, vq)
    lines += gen_rows("vibrational_normal_shock:temperature_ratio", "", vib_shock_t, vq)
    return lines


def _ok(g: Num, m: Num, b: Num) -> bool:
    """Return True when the flow at wave angle b has a cone surface."""
    try:
        tm_surface(g, m, b)
    except ValueError:
        return False
    return True



def main() -> None:
    """Write the reference table."""
    rows = []
    ug = mp.mpf("0.002")
    for name, f in FORWARD.items():
        for g0 in GAMMAS:
            g = f64(g0)
            for m0 in FORWARD_MACH:
                m = f64(m0)
                point = (g, m, ug, m * mp.mpf("0.01"), f(g, m))
                rows.append(row(name, "-", point, partials(f, g, m)))
    for name, (fwd, branches) in INVERSE.items():
        f = FORWARD[fwd]
        for br in branches:
            for g0 in GAMMAS:
                g = f64(g0)
                for m0 in INVERSE_MACH[br]:
                    x = f64(f(g, mp.mpf(m0)))
                    m = solve(f, g, x, br)
                    fg, fm = partials(f, g, m)
                    point = (g, x, ug, x * mp.mpf("0.01"), m)
                    rows.append(row(name, br, point, (-fg / fm, 1 / fm)))
    head = "# Made by tools/oracle/uncertain_reference.py (mpmath, 50 digits). "
    head += "Do not edit by hand.\n"
    cols = "# function\tbranch\tgamma\tx\tu_gamma\tu_x\tvalue\td_gamma\td_x\tstd_dev\n"
    rows += lines_part2()
    rows += lines_part3()
    rows += lines_part3b()
    rows += lines_conical()
    rows += lines_part4()
    OUTPUT.write_text(head + cols + "\n".join(rows) + "\n")
    print(len(rows), "rows", file=sys.stderr)


if __name__ == "__main__":
    main()
