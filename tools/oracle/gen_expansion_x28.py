"""Reference values for conical shocks, shock polars, reflections and the vibrating gas.

Writes tests/expansion_x28/refs.rs. It shares no code with the crate: the shock states
come from the conservation laws solved with mpmath at 50 digits, and the conical flow is
integrated with scipy DOP853. Run: python3 tools/oracle/gen_expansion_x28.py
"""

import pathlib

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

mp.mp.dps = 50
OUT = (
    pathlib.Path(__file__).resolve().parents[2] / "tests" / "expansion_x28" / "refs.rs"
)


def oblique(g: float, m: float, beta: float) -> tuple:
    """Return (deflection, density ratio, p2/p1, M2) from the conservation laws."""
    g, m, beta = mp.mpf(g), mp.mpf(m), mp.mpf(beta)
    mn = m * mp.sin(beta)
    # Mass, momentum and energy of the normal component with p1 = rho1 = 1.
    u1 = mn * mp.sqrt(g)
    h = g / (g - 1) + u1**2 / 2

    def energy(u2: mp.mpf) -> mp.mpf:
        p2 = 1 + u1 * (u1 - u2)
        return g / (g - 1) * p2 * u2 / u1 + u2**2 / 2 - h

    # Deflate the trivial root u2 = u1.
    guess = u1 * ((g - 1) * mn**2 + 2) / ((g + 1) * mn**2) * mp.mpf("1.001")
    u2 = mp.findroot(lambda u: energy(u) / (u - u1), guess)
    p2 = 1 + u1 * (u1 - u2)
    ut = m * mp.sqrt(g) * mp.cos(beta)
    theta = beta - mp.atan(u2 / ut)
    m2 = mp.sqrt((u2**2 + ut**2) / (g * p2 * u2 / u1))
    return theta, u1 / u2, p2, m2


def cone(g: float, m: float, beta: float) -> tuple:
    """Return (cone angle, surface Mach, p_cone/p1) by DOP853."""
    theta, _, p2, m2 = (float(v) for v in oblique(g, m, beta))
    a = (g - 1) / 2
    v = (1 + 1 / (a * m2**2)) ** -0.5

    def rhs(t: float, y: np.ndarray) -> list:
        vr, vt = y
        c = a * (1 - vr * vr - vt * vt)
        return [vt, (vt * vt * vr - c * (2 * vr + vt / np.tan(t))) / (c - vt * vt)]

    def surface(_t: float, y: np.ndarray) -> float:
        return y[1]

    surface.terminal = True
    y0 = [v * np.cos(beta - theta), -v * np.sin(beta - theta)]
    sol = solve_ivp(
        rhs, (beta, 1e-4), y0, method="DOP853", rtol=1e-13, atol=1e-15, events=surface
    )
    angle = sol.t_events[0][0]
    vr = sol.y_events[0][0][0]
    mc = (vr * vr / (a * (1 - vr * vr))) ** 0.5
    pc = p2 * ((1 + a * m2**2) / (1 + a * mc**2)) ** (g / (g - 1))
    return angle, mc, pc


def reflected(g: float, ms: float) -> mp.mpf:
    """Return p5/p2 for a normal shock of Mach ms that reflects from an end wall."""
    _, rho2, p2, _ = oblique(g, ms, mp.pi / 2)
    g, ms = mp.mpf(g), mp.mpf(ms)
    up = ms * mp.sqrt(g) * (1 - 1 / rho2)
    a2 = mp.sqrt(g * p2 / rho2)

    def speed_jump(mr: mp.mpf) -> mp.mpf:
        return 2 * a2 * (mr - 1 / mr) / (g + 1) - up

    mr = mp.findroot(speed_jump, ms)
    return 1 + 2 * g / (g + 1) * (mr**2 - 1)


def cp_over_r(g: mp.mpf, tv: mp.mpf, t: mp.mpf) -> mp.mpf:
    """cp/R of the harmonic-oscillator gas."""
    x = tv / t
    return g / (g - 1) + x**2 * mp.exp(x) / mp.expm1(x) ** 2


def vib(g: float, tv: float, t0: float, t: float) -> tuple:
    """Return (gamma(T), M, p0/p) by quadrature of cp."""
    g, tv, t0, t = (mp.mpf(v) for v in (g, tv, t0, t))
    cp = cp_over_r(g, tv, t)
    gt = cp / (cp - 1)
    dh = mp.quad(lambda s: cp_over_r(g, tv, s), [t, t0])
    ds = mp.quad(lambda s: cp_over_r(g, tv, s) / s, [t, t0])
    return gt, mp.sqrt(2 * dh / (gt * t)), mp.exp(ds)


def vib_shock(g: float, tv: float, m1: float, t1: float) -> tuple:
    """Return (p2/p1, rho2/rho1, T2/T1) of the normal shock in the vibrating gas."""
    g, tv, m1, t1 = (mp.mpf(v) for v in (g, tv, m1, t1))
    cp = cp_over_r(g, tv, t1)
    u1 = m1 * mp.sqrt(cp / (cp - 1) * t1)

    def energy(e: mp.mpf) -> mp.mpf:
        p = 1 + u1**2 / t1 * (1 - e)
        dh = mp.quad(lambda s: cp_over_r(g, tv, s), [t1, t1 * p * e])
        return (dh + u1**2 * (e**2 - 1) / 2) / (1 - e)

    e = mp.findroot(energy, (mp.mpf("0.05"), mp.mpf("0.99") / m1), solver="anderson")
    p = 1 + u1**2 / t1 * (1 - e)
    return p, 1 / e, p * e


def num(v: float) -> str:
    """Format one value as a Rust f64 literal."""
    # Digits in groups of three, as clippy asks. No value here needs an exponent.
    whole, part = repr(float(v)).split(".")
    groups = "_".join(part[i : i + 3] for i in range(0, len(part), 3))
    return f"{int(whole):_}.{groups}"


def table(name: str, width: int, rows: list) -> str:
    """Format one Rust constant table."""
    body = "".join(f"    [{', '.join(num(v) for v in row)}],\n" for row in rows)
    return f"pub(crate) const {name}: &[[f64; {width}]] = &[\n{body}];\n"


def main() -> None:
    """Write the reference file."""
    d = np.pi / 180
    cones = [
        (1.4, m, b * d)
        for m, b in [(1.5, 50), (2, 35), (2, 50), (3, 30), (5, 20), (8, 60)]
    ]
    cones += [(1.667, 2.5, 40 * d), (1.3, 4.0, 25 * d)]
    obl = [
        (1.4, 2.0, 40 * d),
        (1.4, 3.0, 35 * d),
        (1.667, 5.0, 60 * d),
        (1.3, 1.5, 70 * d),
    ]
    polar = [[g, m, b, *oblique(g, m, b)] for g, m, b in obl]
    refl = []
    for g, m, b in [(1.4, 3.0, 30 * d), (1.4, 2.5, 35 * d), (1.667, 4.0, 28 * d)]:
        th, _, p2, m2 = oblique(g, m, b)
        start = mp.asin(1 / m2) + th
        b2 = mp.findroot(lambda x, g=g, m2=m2, th=th: oblique(g, m2, x)[0] - th, start)
        _, _, p32, m3 = oblique(g, m2, b2)
        refl.append([g, m, b, th, m2, b2, m3, p2 * p32])
    ends = [
        [g, ms, reflected(g, ms)] for g, ms in [(1.4, 1.2), (1.4, 3.0), (1.667, 6.0)]
    ]
    states = [(1.4, 3055.0, 1000.0, 300.0), (1.4, 3055.0, 3000.0, 800.0)]
    states += [(1.4, 2270.0, 2000.0, 1500.0)]
    isen = [[*s, *vib(*s)] for s in states]
    shocks = [
        (1.4, 3055.0, 2.0, 300.0),
        (1.4, 3055.0, 5.0, 300.0),
        (1.4, 2270.0, 3.0, 800.0),
    ]
    vs = [[*s, *vib_shock(*s)] for s in shocks]
    head = (
        "// Generated by tools/oracle/gen_expansion_x28.py. Do not edit.\n"
        f"// mpmath {mp.__version__} (50 digits), numpy {np.__version__}, "
        f"scipy {scipy.__version__}.\n\n"
    )
    parts = [
        "// gamma, M1, beta, cone angle, surface Mach, p_cone/p1\n"
        + table("CONE", 6, [[*c, *cone(*c)] for c in cones]),
        "// gamma, M1, beta, theta, rho2/rho1, p2/p1, M2\n" + table("POLAR", 7, polar),
        "// gamma, M1, beta, theta, M2, reflected beta, M3, p3/p1\n"
        + table("REFL", 8, refl),
        "// gamma, incident Mach, p5/p2\n" + table("END_WALL", 3, ends),
        "// gamma, theta_v, T0, T, gamma(T), M, p0/p\n" + table("VIB", 7, isen),
        "// gamma, theta_v, M1, T1, p2/p1, rho2/rho1, T2/T1\n"
        + table("VIB_SHOCK", 7, vs),
    ]
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text(head + "\n".join(parts), encoding="utf-8")


if __name__ == "__main__":
    main()
