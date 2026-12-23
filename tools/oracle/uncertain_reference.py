#!/usr/bin/env python3
"""Reference values and partial derivatives of the uncertain forms (part 2), at 50 digits.

The formulas are written here from the mathematics of the spec files (spec/*.yaml), with
mpmath only. The derivatives are mpmath numerical differentiation of these formulas. An
inverse function is solved with a root search and differentiated through the root. The maximum
deflection uses the envelope theorem: the derivative at the maximum equals the partial
derivative at fixed wave angle. Nothing here reads the Rust derivatives.

Output: tests/data/uncertain_reference.tsv, replayed by tests/uncertain.rs.
Columns: function, regime, then in0, in1, in2 (empty when absent), value, d0, d1, d2.
"""

from mpmath import mp as mpm, mpf, sqrt, sin, cos, tan, atan, asin, findroot, diff, pi, log, exp

mpm.dps = 50
GAMMAS2 = [mpf("1.4"), mpf("1.2"), mpf("1.67")]


def ns_m2(g, m):
    return sqrt(((g - 1) * m**2 + 2) / (2 * g * m**2 - (g - 1)))


def ns_p(g, m):
    return 1 + 2 * g / (g + 1) * (m**2 - 1)


def ns_rho(g, m):
    return (g + 1) * m**2 / ((g - 1) * m**2 + 2)


def ns_t(g, m):
    return ns_p(g, m) / ns_rho(g, m)


def ns_p0(g, m):
    return ns_rho(g, m) ** (g / (g - 1)) * ((g + 1) / (2 * g * m**2 - (g - 1))) ** (1 / (g - 1))


def ns_pitot(g, m):
    m2sq = ns_m2(g, m) ** 2
    return ns_p(g, m) * (1 + (g - 1) / 2 * m2sq) ** (g / (g - 1))


def iso_area(g, m):
    return (1 / m) * (2 / (g + 1) * (1 + (g - 1) / 2 * m**2)) ** ((g + 1) / (2 * (g - 1)))


def inv_iso_density(g, r):
    return sqrt(2 / (g - 1) * (r ** (g - 1) - 1))


def inv_ns_p(g, r):
    return sqrt(1 + (g + 1) / (2 * g) * (r - 1))


def inv_ns_rho(g, r):
    return sqrt(2 * r / ((g + 1) - (g - 1) * r))


def inv_ns_t(g, r):
    return findroot(lambda m: ns_t(g, m) - r, mpf("2.0") + r / 2)


def inv_ns_m2(g, m2):
    return sqrt((2 + (g - 1) * m2**2) / (2 * g * m2**2 - (g - 1)))


def inv_ns_p0(g, r):
    return findroot(lambda m: ns_p0(g, m) - r, mpf("1.5"))


def inv_area(sup):
    def f(g, r):
        br = (mpf(1), mpf(50)) if sup else (mpf("0.001"), mpf(1))
        return findroot(lambda m: iso_area(g, m) - r, br, solver="illinois", tol=mpf(10) ** -45, maxsteps=500)
    return f


def theta(g, m, b):
    return atan(2 / tan(b) * (m**2 * sin(b) ** 2 - 1) / (m**2 * (g + cos(2 * b)) + 2))


def ob_m2(g, m, b):
    mn2 = (m * sin(b)) ** 2
    return sqrt(((g - 1) * mn2 + 2) / (2 * g * mn2 - (g - 1))) / sin(b - theta(g, m, b))


def theta_max(g, m):
    best = max((theta(g, m, mpf(i) / 100), mpf(i) / 100) for i in range(60, 157))[1]
    bs = findroot(lambda b: diff(lambda x: theta(g, m, x), b), best)
    return theta(g, m, bs)


def grad_max(g, m):
    best = max((theta(g, m, mpf(i) / 100), mpf(i) / 100) for i in range(60, 157))[1]
    bs = findroot(lambda b: diff(lambda x: theta(g, m, x), b), best)
    return [diff(lambda x: theta(x, m, bs), g), diff(lambda x: theta(g, x, bs), m)]


def row2(name, regime, f, pts, grads=None):
    out = []
    for p in pts:
        val = f(*p)
        if grads is None:
            gr = [diff(lambda x, i=i: f(*[x if j == i else p[j] for j in range(len(p))]), p[i])
                  for i in range(len(p))]
        else:
            gr = grads(*p)
        cols = [name, regime] + [mpm.nstr(x, 30) for x in p] + [""] * (3 - len(p))
        cols += [mpm.nstr(val, 30)] + [mpm.nstr(x, 30) for x in gr] + [""] * (3 - len(gr))
        out.append("\t".join(cols))
    return out


def lines_part2():
    lines = []
    ms = [mpf("1.5"), mpf("3"), mpf("8")]
    fw = lambda: [(g, m) for g in GAMMAS2 for m in ms]
    for name, f in [("normal_shock_mach", ns_m2), ("normal_shock_pressure_ratio", ns_p),
                    ("normal_shock_density_ratio", ns_rho), ("normal_shock_temperature_ratio", ns_t),
                    ("normal_shock_total_pressure_ratio", ns_p0), ("normal_shock_pitot_ratio", ns_pitot)]:
        lines += row2(name, "", f, fw())
    ratios = [mpf("1.3"), mpf("2.5")]
    lines += row2("isentropic_mach_from_density_ratio", "", inv_iso_density, [(g, r) for g in GAMMAS2 for r in ratios])
    lines += row2("isentropic_mach_from_area_ratio", "sub", inv_area(False), [(g, r) for g in GAMMAS2 for r in ratios])
    lines += row2("isentropic_mach_from_area_ratio", "sup", inv_area(True), [(g, r) for g in GAMMAS2 for r in ratios])
    lines += row2("normal_shock_mach_from_pressure_ratio", "", inv_ns_p, [(g, r) for g in GAMMAS2 for r in [mpf("2"), mpf("9")]])
    lines += row2("normal_shock_mach_from_density_ratio", "", inv_ns_rho, [(g, r) for g in GAMMAS2 for r in [mpf("1.5"), mpf("3")]])
    lines += row2("normal_shock_mach_from_temperature_ratio", "", inv_ns_t, [(g, r) for g in GAMMAS2 for r in [mpf("1.5"), mpf("4")]])
    lines += row2("normal_shock_mach_from_downstream_mach", "", inv_ns_m2, [(g, r) for g in GAMMAS2 for r in [mpf("0.7"), mpf("0.9")]])
    lines += row2("normal_shock_mach_from_total_pressure_ratio", "", inv_ns_p0, [(g, r) for g in GAMMAS2 for r in [mpf("0.9"), mpf("0.5")]])
    bs = [mpf("0.7"), mpf("1.0"), mpf("1.4")]
    pts3 = [(g, m, b) for g in GAMMAS2 for m in [mpf("2"), mpf("4")] for b in bs]
    lines += row2("oblique_shock_deflection", "", theta, pts3)
    lines += row2("oblique_shock_downstream_mach", "", ob_m2, pts3)
    lines += row2("oblique_shock_max_deflection", "", theta_max, [(g, m) for g in GAMMAS2 for m in [mpf("1.5"), mpf("3")]], grad_max)
    return lines

# ==== Part 1 (forward and inverse Mach functions of isentropic and Fanno) ====
"""Reference derivatives of every `_u` function of the library, at 50 digits (mpmath).

The formulas are the gas-dynamics relations as the textbooks give them (the same formulas as in
`spec/`). The script does not read the Rust derivatives and does not call the crate. A derivative
of a forward function is taken by mpmath numerical differentiation of the formula. For an inverse
function the Mach number is found by a bracketing root search of the forward formula, and its
derivatives follow from the implicit-function theorem with the mpmath derivatives of the forward
formula.

Writes tests/data/uncertain_reference.tsv. Run from the repository root:
    python3 -I tools/oracle/uncertain_reference.py
Columns: function, branch, gamma, x, u_gamma, u_x, value, d_gamma, d_x, std_dev.
`x` is the Mach number of a forward function, the ratio or value of an inverse function. The
inputs are rounded to float64 first, so that the Rust test and this script use the same numbers.
"""

import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath as mp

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
    "isentropic_area_ratio": lambda g, m: (t_of(g, m) / c_of(g)) ** (c_of(g) / (g - 1)) / m,
    "fanno_temperature_ratio": lambda g, m: c_of(g) / t_of(g, m),
    "fanno_pressure_ratio": lambda g, m: mp.sqrt(c_of(g) / t_of(g, m)) / m,
    "fanno_density_ratio": lambda g, m: mp.sqrt(t_of(g, m) / c_of(g)) / m,
    "fanno_velocity_ratio": lambda g, m: m * mp.sqrt(c_of(g) / t_of(g, m)),
    "fanno_total_pressure_ratio": lambda g, m: (t_of(g, m) / c_of(g)) ** (c_of(g) / (g - 1)) / m,
    "fanno_friction_parameter": lambda g, m: (1 - m * m) / (g * m * m)
    + c_of(g) / g * mp.log(c_of(g) * m * m / t_of(g, m)),
}

# inverse name -> (forward function, branches)
INVERSE: dict[str, tuple[str, list[str]]] = {
    "isentropic_mach_from_temperature_ratio": ("isentropic_temperature_ratio", ["-"]),
    "fanno_mach_from_friction_parameter": ("fanno_friction_parameter", ["sub", "super"]),
    "fanno_mach_from_total_pressure_ratio": ("fanno_total_pressure_ratio", ["sub", "super"]),
    "fanno_mach_from_temperature_ratio": ("fanno_temperature_ratio", ["-"]),
    "fanno_mach_from_pressure_ratio": ("fanno_pressure_ratio", ["-"]),
}

GAMMAS = [mp.mpf(1.4), mp.mpf(1.1), mp.mpf(5) / 3]
FORWARD_MACH = [0.3, 0.7, 2.0, 5.0]
INVERSE_MACH = {"sub": [0.4, 0.8], "super": [1.5, 3.0], "-": [0.4, 0.8, 1.5, 3.0]}
OUTPUT = Path("tests/data/uncertain_reference.tsv")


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
    head = (
        "# Made by tools/oracle/uncertain_reference.py (mpmath, 50 digits)."
        " Do not edit by hand.\n"
    )
    cols = "# function\tbranch\tgamma\tx\tu_gamma\tu_x\tvalue\td_gamma\td_x\tstd_dev\n"
    rows += lines_part2()
    OUTPUT.write_text(head + cols + "\n".join(rows) + "\n")
    print(len(rows), "rows", file=sys.stderr)


if __name__ == "__main__":
    main()
