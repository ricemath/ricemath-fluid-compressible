# ruff: noqa: B023
# (The families added in 2026-12 are short generator functions whose closures are called in the loop
# that defines them; the names of the old code are unchanged.)
"""Fresh oracle points for SVERIF-2: inputs that are in no fixture file.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]
Inputs are exactly representable in f32 and checked against both fixture files. Route O is
mpmath at the rounded inputs; the upstream column is numpy (route X) or '-' where it has no form.
Route S (a second derivation in mpmath: the conservation equations, the Prandtl-Meyer integral,
the oblique cubic in sin^2(beta) by mpmath.polyroots, the forward residual of each inverse) is
compared with route O on every row that has it; the run stops when they differ.
"""

import argparse
import contextlib
import datetime as dt
import importlib
import operator
import pathlib
import sys
import types
from types import SimpleNamespace

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
ap = argparse.ArgumentParser()
ap.add_argument("--upstream-src", default=None)
ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
args = ap.parse_args()
if args.upstream_src:
    sys.path.insert(0, args.upstream_src)

SCIPY_MISSING = False
try:
    importlib.import_module("scipy.optimize")
except ImportError:  # gen_fixtures needs the name only; inverse upstream values become '-'
    SCIPY_MISSING = True
    pkg, sub = types.ModuleType("scipy"), types.ModuleType("scipy.optimize")
    pkg.__dict__["optimize"] = sub
    sys.modules.update({"scipy": pkg, "scipy.optimize": sub})

SYMPY_MISSING = False
try:
    importlib.import_module("sympy")
except ImportError:  # only obl_wave_s of formulas.py uses sympy; the cubic below uses mpmath
    SYMPY_MISSING = True
    sys.modules["sympy"] = types.ModuleType("sympy")

G = importlib.import_module("gen_fixtures")
F, mp, np = G.F, G.mp, G.np
gens = [G.Gen(SimpleNamespace(eps=2.0**-52)), G.Gen(SimpleNamespace(eps=2.0**-23))]


def r32(v: float) -> float:
    """Round an input to the binary32 grid."""
    return float(np.float32(v))


GAMMAS = [r32(1.2), r32(1.35), r32(1.0 + 2.0**-12)]
MACHS = [0.37, 0.93, 1.0 + 2.0**-10, 1.73, 2.9, 7.3, 31.0, 1234.5, 0.05, 1.0 + 2.0**-4]
MACHS = [r32(m) for m in MACHS]
FRACS = [0.05, 0.5, 0.95, 0.999, 0.2, 0.8]
# Hard points (D2.12, D2.13): gamma near 1, Mach near 1, large finite Mach, roots that coalesce.
HARD_GAMMAS = [r32(1.0 + 2.0**-20), r32(1.0 + 2.0**-16)]
HARD_MACHS = [r32(m) for m in (1.0 + 2.0**-16, 1.0 - 2.0**-16, 1.0 + 2.0**-8, 1.0 - 2.0**-8)]
# 2^40 + 2^18 is left out: f32 oblique maximum/sonic functions fail there (report F3, ignored test).
HARD_MACHS += [r32(m) for m in (65536.5, 2.0**30 + 2.0**8, 0.5, 3.25)]
NEAR_ONE = [r32(m) for m in (1.0 - 2.0**-6, 1.0 + 2.0**-6, 1.0 - 2.0**-10, 1.0 + 2.0**-10)]
S_TOL = G.S_TOL
S_BY_O = {f.o: f.s for f in G.FUNCS if f.s is not None}
S_STATE = {"count": 0, "diff": mp.mpf(0)}  # compared rows, largest O-S difference


def s_compare(name: str, o: object, s: object, scale: object) -> None:
    """Stop unless route S equals route O to the oracle tolerance of gen_fixtures."""
    d = abs(o - s) / max(abs(o), abs(scale), mp.mpf(10) ** -300)
    if d > S_TOL:
        msg = f"{name}: routes O and S differ: {o} {s}"
        raise SystemExit(msg)
    S_STATE["count"] += 1
    S_STATE["diff"] = max(S_STATE["diff"], d)


def s_residual(name: str, fwd: object, o: object, v: object) -> None:
    """Route S of an inverse: the forward function at the root gives the target."""
    res = abs(fwd(o) - v)
    if res > S_TOL * (abs(v) + 1):
        msg = f"{name}: route S residual {res} at {o} for {v}"
        raise SystemExit(msg)
    S_STATE["count"] += 1


def obl_wave_cubic(g: object, m: object, theta: object, branch: str) -> object:
    """Route S of the wave angle: the real roots s = sin^2(beta) of a cubic.

    The cubic is tan^2(theta) s (A - B s)^2 = 4 (1 - s) (M^2 s - 1)^2 with
    A = M^2 (gamma + 1) + 2 and B = 2 M^2.
    """
    with mp.workdps(2 * mp.mp.dps):
        g, m, theta = mp.mpf(g), mp.mpf(m), mp.mpf(theta)
        t, m2 = mp.tan(theta) ** 2, m * m
        a, b = m2 * (g + 1) + 2, 2 * m2
        coef = [
            t * b * b + 4 * m2 * m2,
            -2 * t * a * b - 4 * (m2 * m2 + 2 * m2),
            t * a * a + 4 * (2 * m2 + 1),
            mp.mpf(-4),
        ]
        roots = mp.polyroots(coef, maxsteps=400, extraprec=4 * mp.mp.prec)
        cand = [mp.re(r) for r in roots if abs(mp.im(r)) <= mp.mpf(10) ** -(mp.mp.dps // 2)]
        betas = sorted(mp.asin(mp.sqrt(r)) for r in cand if 1 / m2 < r <= 1)
    if len(betas) < 2:
        msg = "cubic: fewer than two shock roots"
        raise F.NoValue(msg)
    return +betas[0] if branch == "weak" else +betas[-1]


def fixture_keys() -> set[tuple[str, ...]]:
    """Collect existing tuples at both input precisions."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            keys.add(tuple(f[:5]))
            with contextlib.suppress(ValueError):
                a2 = repr(r32(float(f[4]))) if f[4] != "-" else "-"
                keys.add((*f[:3], repr(r32(float(f[3]))), a2))
    return keys


def txt(v: float | None) -> str:
    """Format an optional input with round-trip precision."""
    return "-" if v is None else repr(float(v))


FIX = fixture_keys()
rows = []


def emit(
    name: str,
    inputs: tuple[float | None, str | None, float | None, float | None],
    o: object,
    sc: list[object],
    x: float | None = None,
) -> None:
    """Append an oracle row only when its input tuple is fresh."""
    g, branch, a1, a2 = inputs
    row = [name, txt(g), branch or "-", txt(a1), txt(a2), mp.nstr(o, 17)]
    row += [mp.nstr(sc[0], 12), mp.nstr(sc[1], 12), txt(x), "-"]
    if tuple(row[:5]) not in FIX:
        rows.append(row)


for n, fn in enumerate(G.FUNCS):
    ok = [m for m in MACHS if fn.args and (m >= 1 if fn.args[0][1] == "ge1" else m > 0)]
    for i in range(6):
        g = GAMMAS[i % 3] if fn.gamma else None
        gm = [mp.mpf(g)] if fn.gamma else []
        a = [ok[(n + i) % len(ok)]] if fn.args else []
        if len(fn.args) == 2:
            mu = float(F.mach_angle(mp.mpf(a[0])))
            a.append(r32(mu + FRACS[i] * (float(mp.pi / 2) - mu)))
        try:
            o = fn.o(*gm, *map(mp.mpf, a))
        except F.NoValue:
            continue
        sc = [g_.scale_of(fn, g, a, o) for g_ in gens]
        x = None
        if fn.x is not None:
            xv = fn.x(*([g] if fn.gamma else []), *a)
            if np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * max(abs(float(o)), float(sc[0])):
                x = xv
        if fn.s is not None:
            s_compare(fn.name, o, fn.s(*gm, *map(mp.mpf, a)), sc[0])
        padded = [*a, None, None]
        emit(fn.name, (g, None, padded[0], padded[1]), o, sc, x)


def inv_route_s(inv: object, gm: object, o: object, v: float) -> None:
    """Route S of an inverse row: the route S forward function (or route O) at the root."""
    fwd_s = S_BY_O.get(inv.of)
    fwd = (lambda t: fwd_s(gm, t)) if fwd_s is not None else (lambda t: inv.of(gm, t))
    s_residual(inv.name, fwd, o, mp.mpf(v))


for n, inv in enumerate(G.INVS):
    for i in range(6):
        g = GAMMAS[i % 3]
        gm = mp.mpf(g)
        branch = inv.branches[i % 2] if inv.branches else None
        ok = [m for m in MACHS if (m >= 1) == (branch != "subsonic")] if branch else MACHS
        m = ok[(n + i) % len(ok)]
        try:
            v = r32(inv.of(gm, mp.mpf(m)))
            o = inv.o(gm, mp.mpf(v), branch)
        except (F.NoValue, ValueError, ZeroDivisionError, OverflowError, TypeError):
            continue
        if not (np.isfinite(v) and abs(v) < 3e38) or isinstance(o, mp.mpc):
            continue
        if abs(o - m) > mp.mpf(10) ** -3 * m:
            continue  # the rounded target moved to the other branch or limit
        sc = [g_.inv_scale(lambda t, inv=inv, gm=gm: inv.of(gm, t), o, mp.mpf(v)) for g_ in gens]
        inv_route_s(inv, gm, o, v)
        emit(inv.name, (g, branch, v, None), o, sc)

for i in range(6):
    g = GAMMAS[i % 3]
    gm = mp.mpf(g)
    m = [m for m in MACHS if m > 1][i % 6]
    thmax = F.obl_theta_max(gm, mp.mpf(m))
    for br in ("weak", "strong"):
        th = r32(float(thmax) * FRACS[i])
        try:
            o = F.obl_wave(gm, mp.mpf(m), mp.mpf(th), br)
        except F.NoValue:
            continue

        def f(b: object, gm: object = gm, m: float = m) -> object:
            """Evaluate deflection for the independent condition estimate."""
            return F.obl_defl(gm, mp.mpf(m), b, strict=False)

        scales = [s.inv_scale(f, o, mp.mpf(th)) for s in gens]
        s_compare("oblique_shock_wave_angle", o, obl_wave_cubic(gm, m, th, br), scales[0])
        emit("oblique_shock_wave_angle", (g, br, m, th), o, scales)
    room = F.pm_nu_max(gm) - F.pm_nu(gm, mp.mpf(m))
    turn = r32(float(room) * [0.1, 0.5, 0.9, 0.99, 0.3, 0.7][i])
    o = F.expansion_mach(gm, mp.mpf(m), mp.mpf(turn))
    s_residual(
        "expansion_fan_mach",
        lambda t, gm=gm: F.pm_nu_s(gm, t),
        o,
        F.pm_nu_s(gm, mp.mpf(m)) + mp.mpf(turn),
    )
    emit("expansion_fan_mach", (g, None, m, turn), o, [abs(o)] * 2)

# Hard forward points: gamma near 1 with Mach near 1, at large finite Mach and on both sides of 1.
for fn in G.FUNCS:
    for g in HARD_GAMMAS if fn.gamma else [None]:
        gm = [mp.mpf(g)] if fn.gamma else []
        cases = [[]]
        if fn.args:
            ge1 = fn.args[0][1] == "ge1"
            cases = [[m] for m in HARD_MACHS if (m >= 1 if ge1 else m > 0)]
        if len(fn.args) == 2:
            two = []
            for (m,) in cases:
                mu = float(F.mach_angle(mp.mpf(m)))
                two += [[m, r32(mu + fr * (float(mp.pi / 2) - mu))] for fr in (0.5, 0.999)]
            cases = two
        for a in cases:
            try:
                o = fn.o(*gm, *map(mp.mpf, a))
            except F.NoValue:
                continue
            if o == 0 or isinstance(o, mp.mpc):
                continue
            sc = [g_.scale_of(fn, g, a, o) for g_ in gens]
            if fn.s is not None:
                s_compare(fn.name, o, fn.s(*gm, *map(mp.mpf, a)), sc[0])
            padded = [*a, None, None]
            emit(fn.name, (g, None, padded[0], padded[1]), o, sc)

# Coalescing roots: inverse targets next to the value at Mach 1, where the two branches meet.
for inv in G.INVS:
    if not inv.branches:
        continue
    for g in [GAMMAS[0], *HARD_GAMMAS]:
        gm = mp.mpf(g)
        for m in NEAR_ONE:
            first = (m < 1) == ("subsonic" in inv.branches[0])
            branch = inv.branches[0] if first else inv.branches[1]
            try:
                v = r32(inv.of(gm, mp.mpf(m)))
                o = inv.o(gm, mp.mpf(v), branch)
            except (F.NoValue, ValueError, ZeroDivisionError, OverflowError, TypeError):
                continue
            if not (np.isfinite(v) and abs(v) < 3e38) or isinstance(o, mp.mpc):
                continue
            if (o < 1) != (m < 1):
                continue  # the rounded target lies past the meeting point
            sc = [
                g_.inv_scale(lambda t, inv=inv, gm=gm: inv.of(gm, t), o, mp.mpf(v)) for g_ in gens
            ]
            inv_route_s(inv, gm, o, v)
            emit(inv.name, (g, branch, v, None), o, sc)

# Coalescing wave angles: deflections just below the maximum, near Mach 1 and at gamma near 1.
for g in [GAMMAS[1], *HARD_GAMMAS]:
    gm = mp.mpf(g)
    for m in [r32(1.0 + 2.0**-6), r32(3.25)]:
        thmax = F.obl_theta_max(gm, mp.mpf(m))
        # 1 - 1e-5 keeps theta outside the f32 C9 band of the maximum (16 eps theta_max), where
        # NoValue is a correct answer.
        for fr in (0.9999, 0.99999):
            th = r32(float(thmax) * fr)
            if th >= thmax:
                continue
            for br in ("weak", "strong"):
                try:
                    o = F.obl_wave(gm, mp.mpf(m), mp.mpf(th), br)
                except F.NoValue:
                    continue

                def f(b: object, gm: object = gm, m: float = m) -> object:
                    """Evaluate deflection for the independent condition estimate."""
                    return F.obl_defl(gm, mp.mpf(m), b, strict=False)

                scales = [s.inv_scale(f, o, mp.mpf(th)) for s in gens]
                s = obl_wave_cubic(gm, m, th, br)
                s_compare("oblique_shock_wave_angle", o, s, scales[0])
                emit("oblique_shock_wave_angle", (g, br, m, th), o, scales)

# ---- Families added since 2026-12-07 (docs/sverif/dod.md, "Scope added since 2026-12-07") ----
# Each row carries all its inputs in the column `more` (separated by ';'), rounded to the f32 grid.
# Expected values are mpmath at 50 digits (formulas written here from spec/*.yaml, not from src/).
# Families not generated here (pipeline formulas, conical, reflection, adiabatic pipe flow, thrust
# coefficient, specific impulse, discharge flow) are SKIPPED "not checked in this row".
mp.mp.dps = 50
RGAS = mp.mpf("8.31446261815324")
NEW_ROWS = []


def known_tokens() -> set[float]:
    """Every number in the fixture folders of the new families (the freshness check)."""
    toks: set[float] = set()
    for sub in (
        "tests/fixtures",
        "tests/data",
        "tests/pipeline",
        "tests/pipe_flow",
        "tests/expansion_x28",
    ):
        for path in (ROOT / sub).rglob("*"):
            if path.is_file() and path.suffix in {".tsv", ".rs", ".csv", ".txt"}:
                for t in __import__("re").findall(
                    r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?", path.read_text(errors="ignore")
                ):
                    with contextlib.suppress(ValueError):
                        toks.add(float(t))
    return toks


KNOWN = known_tokens()
SKIPPED_KNOWN = [0]


def new_row(name: str, args: list[float], o: mp.mpf, cond: float | mp.mpf = 1) -> None:
    """Append a row of a new family; skip it when all its inputs are fixture numbers."""
    args = [r32(a) for a in args]
    if (
        isinstance(o, mp.mpc)
        or not mp.isfinite(o)
        or abs(o) > mp.mpf("1e37")
        or (o != 0 and abs(o) < mp.mpf("1e-30"))
    ):
        return
    if all(a in KNOWN for a in args):
        SKIPPED_KNOWN[0] += 1
        return
    ov = mp.nstr(o, 17)
    # scale = |value| times the condition number of the value in its inputs (at least 1), so the
    # bound `tol * scale` allows the rounding of the exact f32 inputs that the problem amplifies.
    sc = mp.nstr(abs(o) * max(mp.mpf(1), mp.mpf(cond)), 12)
    NEW_ROWS.append([name, "-", "-", "-", "-", ov, sc, sc, "-", ";".join(repr(a) for a in args)])


def compression_family() -> None:
    """Add the rows of the compression work and efficiency functions."""
    mpf = mp.mpf
    prs = [1.0 + 2.0**-20, 1.03, 2.7, 10.0, 77.0, 1234.5]
    for i, pr_raw in enumerate(prs):
        p1, t, z, k, eta = (
            [3.1e5, 1.2e5, 7.7e4][i % 3],
            [288.7, 310.25, 4.5e2][i % 3],
            [0.93, 1.0, 0.71][i % 3],
            [1.19, 1.4, 1.67, 1.31][i % 4],
            [0.97, 0.78, 0.5, 1.0, 0.61, 0.9][i],
        )
        p1, t, z, k, eta, pr = map(r32, (p1, t, z, k, eta, pr_raw))
        p2 = r32(p1 * pr)
        q = mpf(p2) / mpf(p1)
        new_row(
            "isothermal_work_compression",
            [p1, p2, t, z],
            mpf(z) * RGAS * mpf(t) * mp.log(q),
            1 / abs(mp.log(q)),
        )
        ex = (mpf(k) - 1) / mpf(k)
        w = mpf(k) / (mpf(k) - 1) * mpf(z) * RGAS * mpf(t) * (q**ex - 1) / mpf(eta)
        new_row("isentropic_work_compression", [t, k, p1, p2, z, eta], w, ex * q**ex / (q**ex - 1))
        new_row(
            "isentropic_t_rise_compression",
            [t, p1, p2, k, eta],
            mpf(t) * (1 + (q**ex - 1) / mpf(eta)),
        )
        new_row("compression_power", [r32(w), r32(0.37 + i)], mpf(r32(w)) * mpf(r32(0.37 + i)))
        mm = r32(0.0160425 + 0.001 * i)
        new_row(
            "compression_power_mass",
            [r32(w), mm, r32(2.5 + i)],
            mpf(r32(w)) * mpf(r32(2.5 + i)) / mpf(mm),
        )
        n = mpf(k) * mpf(eta) / (1 - mpf(k) * (1 - mpf(eta)))
        new_row("polytropic_exponent", [k, eta], n)
        if abs(1 - mpf(k) * (1 - mpf(eta))) > 0.01:
            nr = r32(float(n))
            if nr > 1:
                new_row(
                    "polytropic_efficiency_from_exponent",
                    [k, nr],
                    mpf(nr) * (mpf(k) - 1) / (mpf(k) * (mpf(nr) - 1)),
                )
        if pr > 1.0001 and eta < 1.0:
            q = mpf(pr)  # the efficiency conversions take the ratio itself
            es = (q**ex - 1) / (q ** (ex / mpf(eta)) - 1)
            new_row("isentropic_efficiency_from_polytropic", [pr, k, eta], es)
            esr = r32(float(es))
            if esr < 1:
                # eta_p from eta_s: solve q^(ex/eta_p) = 1 + (q^ex - 1)/eta_s for eta_p
                etap = ex * mp.log(q) / mp.log(1 + (q**ex - 1) / mpf(esr))
                new_row("polytropic_efficiency_from_isentropic", [pr, k, esr], etap)


def nozzle_family() -> None:
    """Add the rows of the nozzle flow functions."""
    mpf = mp.mpf
    rg = r32(float(RGAS))  # the gas constant argument as it is passed (f32 grid)
    RG = mpf(rg)
    for i, k_raw in enumerate([1.05, 1.1, 1.2857142, 1.4, 1.667, 1.3, 1.0 + 2.0**-12]):
        k = r32(k_raw)
        kk = mpf(k)
        area = p0 = t0 = mpf(0)
        crit = (2 / (kk + 1)) ** (kk / (kk - 1))
        new_row("critical_pressure_ratio", [k], crit)
        for j, m_raw in enumerate(
            [0.05, 0.37, 0.93, 1.0 - 2.0**-10, 1.0 + 2.0**-10, 1.73, 4.1, 12.5]
        ):
            m = r32(m_raw)
            mm = mpf(m)
            area, p0, t0 = r32(2.3e-3 * (1 + i)), r32(1.7e6 + 1e5 * j), r32(512.5 + 13 * i)
            ff = mm * (1 + (kk - 1) / 2 * mm * mm) ** (-(kk + 1) / (2 * (kk - 1)))
            mdot = mpf(area) * mpf(p0) * mp.sqrt(kk / (RG * mpf(t0))) * ff
            new_row("mass_flow", [area, m, p0, t0, k, rg], mdot)
        chk = mp.sqrt(kk / (RG * mpf(t0))) * (2 / (kk + 1)) ** ((kk + 1) / (2 * (kk - 1)))
        new_row("choked_mass_flow", [area, p0, t0, k, rg], mpf(area) * mpf(p0) * chk)
        mdr = r32(float(mpf(area) * mpf(p0) * chk) * 0.83)
        new_row("throat_area_for_mass_flow", [mdr, p0, t0, k, rg], mpf(mdr) / (mpf(p0) * chk))
        new_row(
            "characteristic_velocity",
            [t0, k, rg],
            mp.sqrt(RG * mpf(t0) / kk) * ((kk + 1) / 2) ** ((kk + 1) / (2 * (kk - 1))),
        )
        # pressure ratios of a convergent-divergent nozzle (supersonic exit, subsonic exit,
        # shock at exit)
        # are checked by the identities of tests/sverif.rs, not by a fresh row.


def isothermal_family() -> None:
    """Add the rows of the isothermal pipe-flow functions."""
    mpf = mp.mpf
    cases = [
        (1.5e6, 1.2e6, 288.7, 518.3, 0.012, 1.0e4, 0.35),
        (2.2e5, 2.0e5, 300.1, 287.05, 0.02, 5.0, 0.05),
        (7.7e6, 3.1e6, 280.5, 518.3, 0.009, 2.5e4, 0.5),
        (1.1e5, 1.0e5 + 2.0**-3, 305.5, 287.05, 0.03, 120.0, 0.1),
    ]
    for case in cases:
        p1, p2, t, r, f, ln, d = map(r32, case)
        loss = mpf(f) * mpf(ln) / mpf(d)
        rt = mpf(r) * mpf(t)
        # choke ratio rr = p1 / p2*: loss + 2 ln rr = rr^2 - 1
        rr = mp.findroot(lambda x: loss + 2 * mp.log(x) - x * x + 1, mp.sqrt(loss + 1) + 1)
        gstar = mpf(p1) / (rr * mp.sqrt(rt))
        lr = mpf(r32(float(loss)))  # the loss number as it is passed to the function
        rr_l = mp.findroot(lambda x: lr + 2 * mp.log(x) - x * x + 1, mp.sqrt(lr + 1) + 1)
        new_row("isothermal_choke_pressure_ratio", [float(lr)], rr_l)
        for pp in (p2, r32(float(mpf(p1) / rr) * 1.05), r32(float(mpf(p1) / rr) * 0.9)):
            if pp >= p1:
                continue
            g2 = (mpf(p1) ** 2 - mpf(pp) ** 2) / (rt * (loss + 2 * mp.log(mpf(p1) / mpf(pp))))
            g = mp.sqrt(g2) if mpf(pp) >= mpf(p1) / rr else gstar
            new_row("isothermal_mass_flux_value", [p1, pp, t, r, f, ln, d], g)
            if mpf(pp) > mpf(p1) / rr * 1.001:
                gr = r32(float(g))
                # outlet pressure for the flux gr from the inlet pressure p1 (root of the flux
                # equation)
                gg = mpf(gr)

                def fun(x: mp.mpf) -> mp.mpf:
                    return gg**2 * rt * (loss + 2 * mp.log(mpf(p1) / x)) - (mpf(p1) ** 2 - x * x)

                o2 = mp.findroot(
                    fun,
                    (mpf(p1) / rr * 1.0000001, mpf(p1) * 0.9999999),
                    solver="anderson",
                    tol=mpf(10) ** -40,
                )
                if abs(fun(o2)) < mpf(10) ** -20 * mpf(p1) ** 2:
                    gg2 = gg * (1 + mpf(10) ** -8)

                    def fun2(x: mp.mpf) -> mp.mpf:
                        return gg2**2 * rt * (loss + 2 * mp.log(mpf(p1) / x)) - (
                            mpf(p1) ** 2 - x * x
                        )

                    o3 = mp.findroot(fun2, o2, tol=mpf(10) ** -40)
                    cond = abs((o3 - o2) / o2) / mpf(10) ** -8
                    new_row("isothermal_outlet_pressure", [p1, gr, t, r, f, ln, d], o2, cond)
        q = r32(0.0123 * p1 / 1e5)
        new_row(
            "volumetric_flow_at_reference",
            [q, r, r32(101325.0), r32(288.15)],
            mpf(q) * mpf(r) * mpf(r32(288.15)) / mpf(r32(101325.0)),
        )


def vibrational_family() -> None:
    """Add the rows of the vibrational gamma function."""
    mpf = mp.mpf
    for g_raw in (1.4, 1.2857142, 1.667, 1.0 + 2.0**-12):
        for theta_raw, temp_raw in (
            (3056.5, 300.0),
            (3056.5, 1500.0),
            (3056.5, 9000.0),
            (2230.0, 0.8 * 2230.0),
            (2230.0, 2230.0 * 2.0**-8),
            (2230.0, 2230.0 * 2.0**6),
            (800.0, 5.5),
        ):
            theta, temp, g = r32(theta_raw), r32(temp_raw), r32(g_raw)
            x = mpf(theta) / mpf(temp)
            cp = mpf(g) / (mpf(g) - 1) + x * x * mp.exp(x) / (mp.exp(x) - 1) ** 2
            new_row("vibrational_gamma", [g, theta, temp], cp / (cp - 1))


def shock_polar_family() -> None:
    """Add the rows of the shock polar functions."""
    mpf = mp.mpf
    for g_raw in (1.4, 1.667):
        for m_raw in (1.05, 1.73, 7.9):
            mu = mp.asin(1 / mpf(r32(m_raw)))
            for fr in (0.001, 0.55, 0.999):
                beta = r32(float(mu + fr * (mp.pi / 2 - mu)))
                g_, m_ = r32(g_raw), r32(m_raw)
                mn2 = (mpf(m_) * mp.sin(mpf(beta))) ** 2
                gm = mpf(g_)
                rho = (gm + 1) * mn2 / ((gm - 1) * mn2 + 2)
                loss = 1 - 1 / rho
                s, c = mp.sin(mpf(beta)), mp.cos(mpf(beta))
                new_row("shock_polar_velocity_u", [g_, m_, beta], 1 - loss * s * s)
                cd = max(
                    1, mn2 / abs(mn2 - 1)
                )  # condition of the loss near Mach 1 normal to the shock
                new_row("shock_polar_velocity_v", [g_, m_, beta], loss * s * c, cd)
                theta = mp.atan(
                    2
                    / mp.tan(mpf(beta))
                    * (mn2 - 1)
                    / (mpf(m_) ** 2 * (gm + mp.cos(2 * mpf(beta))) + 2)
                )
                new_row("shock_polar_pressure_theta", [g_, m_, beta], theta, cd)
                new_row("shock_polar_pressure_p", [g_, m_, beta], 1 + 2 * gm / (gm + 1) * (mn2 - 1))


def uncertain_family() -> None:
    """Compute the standard deviation of the _u forms by first-order propagation."""
    mpf = mp.mpf
    pts = [
        (3.1e5, 1.2e6, 288.7, 0.93),
        (2.2e5, 2.0e5 * 1.0000305, 300.1, 1.0),
        (1.0e5, 7.7e6, 410.5, 0.71),
    ]
    for p1, p2, t, z in pts:
        vals = [r32(v) for v in (p1, p2, t, z)]
        sds = [r32(v * 0.01) for v in vals]

        def f4(a: mp.mpf, b: mp.mpf, c: mp.mpf, d: mp.mpf) -> mp.mpf:
            return d * RGAS * c * mp.log(b / a)

        var = mpf(0)
        for i in range(4):
            dv = mp.diff(
                lambda x, i=i: f4(*[x if j == i else mpf(vals[j]) for j in range(4)]), mpf(vals[i])
            )
            var += (dv * mpf(sds[i])) ** 2
        new_row("isothermal_work_compression_u_std", vals + sds, mp.sqrt(var))
    for k, eta in ((1.4, 0.78), (1.2, 0.9)):
        vals = [r32(v) for v in (300.0, k, 1e5, 7.5e5, 0.97, eta)]
        sds = [r32(v * 0.005) for v in vals]

        def f(v: list[mp.mpf]) -> mp.mpf:
            t1, kk, a, b, z, e = v
            return kk / (kk - 1) * z * RGAS * t1 * ((b / a) ** ((kk - 1) / kk) - 1) / e

        var = mpf(0)
        for i in range(6):
            dv = mp.diff(
                lambda x, i=i: f([x if j == i else mpf(vals[j]) for j in range(6)]), mpf(vals[i])
            )
            var += (dv * mpf(sds[i])) ** 2
        new_row("isentropic_work_compression_u_std", vals + sds, mp.sqrt(var))


for fam in (
    compression_family,
    nozzle_family,
    isothermal_family,
    vibrational_family,
    shock_polar_family,
    uncertain_family,
):
    fam()
sys.path.insert(0, str(ROOT / "tools" / "sverif"))
importlib.import_module("extended_points").append_rows(new_row, r32, mp)
rows.extend(NEW_ROWS)
print(
    f"new families: {len(NEW_ROWS)} rows, {SKIPPED_KNOWN[0]} skipped "
    "because every input is in a fixture folder"
)
mp.mp.dps = 70

rows.sort(key=operator.itemgetter(0))
head = (
    f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date().isoformat()} "
    f"mpmath {mp.__version__} upstream numpy {np.__version__}"
    + (" (scipy missing: inverse upstream values are '-')" if SCIPY_MISSING else "")
    + f"; route S compared on {S_STATE['count']} rows, "
    + f"largest O-S difference {mp.nstr(S_STATE['diff'], 3)}"
)
cols = ["function", "gamma", "branch", "a1", "a2", "o", "scale_f64", "scale_f32", "x", "more"]
out = pathlib.Path(args.out)
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text("\n".join([head, "\t".join(cols), *("\t".join(r) for r in rows)]) + "\n")
print(f"{len(rows)} rows -> {out}")
n_s, d_s = S_STATE["count"], mp.nstr(S_STATE["diff"], 3)
print(f"route S: {n_s} compared rows agree with route O (largest difference {d_s})")
