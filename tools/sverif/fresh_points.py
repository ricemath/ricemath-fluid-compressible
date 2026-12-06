"""Fresh oracle points for SVERIF-2: inputs that are in no fixture file.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]

The oracle modules of tools/oracle/ are imported and not changed. Every input is exactly
representable in f32 (so one row serves f32 and f64) and is checked against both fixture
files. Route O is mpmath at 70 digits at the rounded inputs. The upstream column is the numpy
value of route X (forward functions); it is '-' where scipy is missing or numpy has no form.
--upstream-src PATH puts a local copy of the numpy or scipy packages on sys.path.
"""

import argparse
import datetime
import importlib
import pathlib
import sys
import types
from types import SimpleNamespace

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
sys.path.insert(0, str(ORACLE))

ap = argparse.ArgumentParser()
ap.add_argument("--upstream-src", default=None)
ap.add_argument("--out", default=str(ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"))
args = ap.parse_args()
if args.upstream_src:
    sys.path.insert(0, args.upstream_src)

SCIPY_MISSING = False
try:
    importlib.import_module("scipy.optimize")
except ImportError:
    SCIPY_MISSING = True
    pkg = types.ModuleType("scipy")
    sub = types.ModuleType("scipy.optimize")
    pkg.optimize = sub
    sys.modules["scipy"] = pkg
    sys.modules["scipy.optimize"] = sub

G = importlib.import_module("gen_fixtures")
F = G.F
mp = G.mp
np = G.np

gens = {
    "f64": G.Gen(SimpleNamespace(eps=2.0**-52)),
    "f32": G.Gen(SimpleNamespace(eps=2.0**-23)),
}


def r32(v):
    return float(np.float32(v))


GAMMAS = [r32(1.2), r32(1.35), r32(1.0 + 2.0**-12)]
MACHS = [0.37, 0.93, 1.0 + 2.0**-10, 1.73, 2.9, 7.3, 31.0, 1234.5, 0.05, 1.0 + 2.0**-4]
MACHS = [r32(m) for m in MACHS]
FRACS = [0.05, 0.5, 0.95, 0.999, 0.2, 0.8]


def fixture_keys():
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith("#") or line.startswith("function"):
                continue
            f = line.split("\t")
            keys.add(tuple(f[:5]))
            try:
                keys.add((f[0], f[1], f[2], r32(float(f[3])), r32(float(f[4])) if f[4] != "-" else "-"))
            except ValueError:
                pass
    return keys


def txt(v):
    return "-" if v is None else repr(float(v))


FIX = fixture_keys()
rows = []


def emit(name, g, branch, a1, a2, o, scale64, scale32, x):
    key = (name, txt(g) if g is not None else "-", branch or "-", txt(a1), txt(a2))
    if key in FIX:
        return
    rows.append(
        [
            name,
            txt(g),
            branch or "-",
            txt(a1),
            txt(a2),
            mp.nstr(o, 17),
            mp.nstr(scale64, 12),
            mp.nstr(scale32, 12),
            "-" if x is None else repr(float(x)),
        ]
    )


def valid_machs(rule, offset):
    ms = [m for m in MACHS if (m >= 1 if rule == "ge1" else m > 0)]
    return [ms[(offset + i) % len(ms)] for i in range(6)]


for n, fn in enumerate(G.FUNCS):
    for i in range(6):
        g = GAMMAS[i % 3] if fn.gamma else None
        gm = mp.mpf(g) if g is not None else None
        if not fn.args:
            ms = [None]
        else:
            ms = [valid_machs(fn.args[0][1], n)[i]]
        a = [] if ms == [None] else [ms[0]]
        if len(fn.args) == 2:
            mu = float(F.mach_angle(mp.mpf(a[0])))
            b = r32(mu + FRACS[i] * (float(mp.pi / 2) - mu))
            a.append(b)
        am = [mp.mpf(v) for v in a]
        try:
            o = fn.o(*(([gm] if fn.gamma else []) + am))
        except F.NoValue:
            continue
        sc = [g_.scale_of(fn, g, a, o) for g_ in gens.values()]
        x = None
        if fn.x is not None:
            xv = fn.x(*(([g] if fn.gamma else []) + a))
            if np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * max(abs(float(o)), float(sc[0])):
                x = xv
        emit(fn.name, g, None, a[0] if a else None, a[1] if len(a) > 1 else None, o, sc[0], sc[1], x)

for n, inv in enumerate(G.INVS):
    for i in range(6):
        g = GAMMAS[i % 3]
        gm = mp.mpf(g)
        branch = None
        if inv.branches:
            branch = inv.branches[i % 2]
        ok = [m for m in MACHS if (m >= 1) == (branch != "subsonic")] if branch else MACHS
        m = ok[(n + i) % len(ok)]
        try:
            v = r32(inv.of(gm, mp.mpf(m)))
            vm = mp.mpf(v)
            o = inv.o(gm, vm, branch)
        except (F.NoValue, ValueError, ZeroDivisionError, OverflowError, TypeError):
            continue
        if not (v == v and abs(v) < 3e38) or isinstance(o, mp.mpc):
            continue
        if abs(o - m) > mp.mpf(10) ** -3 * m:
            continue  # the rounded target moved to the other branch or limit
        sc = [g_.inv_scale(lambda t: inv.of(gm, t), o, vm) for g_ in gens.values()]
        emit(inv.name, g, branch, v, None, o, sc[0], sc[1], None)

for i in range(6):
    g = GAMMAS[i % 3]
    gm = mp.mpf(g)
    m = [m for m in MACHS if m > 1][i % 6]
    thmax = F.obl_theta_max(gm, mp.mpf(m))
    for br in ("weak", "strong"):
        th = r32(float(thmax) * [0.05, 0.5, 0.95, 0.999, 0.2, 0.8][i])
        thm = mp.mpf(th)
        try:
            o = F.obl_wave(gm, mp.mpf(m), thm, br)
        except F.NoValue:
            continue
        f = lambda b: F.obl_defl(gm, mp.mpf(m), b, strict=False)
        sc = [g_.inv_scale(f, o, thm) for g_ in gens.values()]
        emit("oblique_shock_wave_angle", g, br, m, th, o, sc[0], sc[1], None)
    nu1 = F.pm_nu(gm, mp.mpf(m))
    room = F.pm_nu_max(gm) - nu1
    turn = r32(float(room) * [0.1, 0.5, 0.9, 0.99, 0.3, 0.7][i])
    o = F.expansion_mach(gm, mp.mpf(m), mp.mpf(turn))
    emit("expansion_fan_mach", g, None, m, turn, o, abs(o), abs(o), None)

rows.sort(key=lambda r: r[0])
date = datetime.date.today().isoformat()
head = (
    f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} "
    f"upstream numpy {np.__version__}"
    + (" (scipy missing: inverse upstream values are '-')" if SCIPY_MISSING else "")
)
cols = ["function", "gamma", "branch", "a1", "a2", "o", "scale_f64", "scale_f32", "x"]
out = pathlib.Path(args.out)
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(
    head + "\n" + "\t".join(cols) + "\n" + "\n".join("\t".join(r) for r in rows) + "\n"
)
print(f"{len(rows)} rows -> {out}")
