"""Fresh oracle points for SVERIF-2: inputs that are in no fixture file.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]
Inputs are exactly representable in f32 and checked against both fixture files. Route O is
mpmath at the rounded inputs; the upstream column is numpy (route X) or '-' where it has no form.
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
except ImportError:  # only route S of formulas.py uses sympy; no fresh row calls route S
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
    row += [mp.nstr(sc[0], 12), mp.nstr(sc[1], 12), txt(x)]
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
        padded = [*a, None, None]
        emit(fn.name, (g, None, padded[0], padded[1]), o, sc, x)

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
        emit("oblique_shock_wave_angle", (g, br, m, th), o, scales)
    room = F.pm_nu_max(gm) - F.pm_nu(gm, mp.mpf(m))
    turn = r32(float(room) * [0.1, 0.5, 0.9, 0.99, 0.3, 0.7][i])
    o = F.expansion_mach(gm, mp.mpf(m), mp.mpf(turn))
    emit("expansion_fan_mach", (g, None, m, turn), o, [abs(o)] * 2)

rows.sort(key=operator.itemgetter(0))
head = (
    f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date().isoformat()} "
    f"mpmath {mp.__version__} upstream numpy {np.__version__}"
    + (" (scipy missing: inverse upstream values are '-')" if SCIPY_MISSING else "")
    + (" (sympy missing: route S not used)" if SYMPY_MISSING else "")
)
cols = ["function", "gamma", "branch", "a1", "a2", "o", "scale_f64", "scale_f32", "x"]
out = pathlib.Path(args.out)
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text("\n".join([head, "\t".join(cols), *("\t".join(r) for r in rows)]) + "\n")
print(f"{len(rows)} rows -> {out}")
