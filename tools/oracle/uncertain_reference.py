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
    OUTPUT.write_text(head + cols + "\n".join(rows) + "\n")
    print(len(rows), "rows", file=sys.stderr)


if __name__ == "__main__":
    main()
