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
    name: str, inputs: tuple[float | None, str | None, float | None, float | None],
    o: object, sc: list[object], x: float | None = None,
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
    s_residual("expansion_fan_mach", lambda t, gm=gm: F.pm_nu_s(gm, t), o,
               F.pm_nu_s(gm, mp.mpf(m)) + mp.mpf(turn))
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
