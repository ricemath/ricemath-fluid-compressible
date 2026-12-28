"""Reference values for src/nozzle.rs: mpmath (30 digits) with its own bisection root finder.

Shares no code with the crate. Writes tests/data/nozzle_reference.tsv (do not edit by hand):
    python3 -I tools/oracle/gen_nozzle.py tests/data/nozzle_reference.tsv
Each row: name, then input fields, then expected fields, tab separated.
Relations are derived from mass flow = density * speed * area with the isentropic relations.
"""

import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

from mpmath import mp, mpf, sqrt

# mpmath installs arithmetic methods dynamically; its number type is untyped.
Real = Any

mp.dps = 30
G0 = mpf("9.80665")


def fpar(k: Real, m: Real) -> Real:
    """Return fpar."""
    return sqrt(k) * m * (1 + (k - 1) / 2 * m * m) ** (-(k + 1) / (2 * (k - 1)))


def pr(k: Real, m: Real) -> Real:  # p/p0
    """Return pr."""
    return (1 + (k - 1) / 2 * m * m) ** (-k / (k - 1))


def arat(k: Real, m: Real) -> Real:
    """Return arat."""
    return (1 / m) * ((2 / (k + 1)) * (1 + (k - 1) / 2 * m * m)) ** (
        (k + 1) / (2 * (k - 1))
    )


def ptr(k: Real, m: Real) -> Real:
    """Return ptr."""
    return ((k + 1) * m * m / ((k - 1) * m * m + 2)) ** (k / (k - 1)) * (
        (k + 1) / (2 * k * m * m - (k - 1))
    ) ** (1 / (k - 1))


def bisect(
    f: Callable[[Real], Real], lo: Real, hi: Real, target: Real, *, increasing: bool
) -> Real:
    """Own root finder: f(x) = target on [lo, hi], f monotone."""
    for _ in range(300):
        mid = (lo + hi) / 2
        if (f(mid) < target) == increasing:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def machs(k: Real, ar: Real) -> tuple[Real, Real]:
    """Return machs."""
    sub = bisect(lambda m: arat(k, m), mpf("1e-9"), mpf(1), ar, increasing=False)
    sup = bisect(lambda m: arat(k, m), mpf(1), mpf(100), ar, increasing=True)
    return sub, sup


def ratios(k: Real, ar: Real) -> tuple[Real, Real, Real, Real]:
    """Return ratios."""
    m1, m3 = machs(k, ar)
    r1, r3 = pr(k, m1), pr(k, m3)
    r2 = r3 * (1 + 2 * k / (k + 1) * (m3 * m3 - 1))
    return r1, r2, r3, m3


def cf(k: Real, ar: Real, amb: Real) -> Real:
    """Return cf."""
    _r1, _r2, r3, m3 = ratios(k, ar)
    mom = fpar(k, 1) * m3 * sqrt(k) * (1 + (k - 1) / 2 * m3 * m3) ** (-mpf(1) / 2)
    return mom + (r3 - amb) * ar


def fmt(*v: Real | int | str) -> str:
    """Return fmt."""
    return "\t".join(
        str(x) if isinstance(x, (str, int)) else str(mp.nstr(x, 25)) for x in v
    )


def shock_row(k: Real, ar: Real, x: Real) -> tuple[str, str]:
    """Return shock row."""
    me = bisect(
        lambda m: fpar(k, m) / pr(k, m),
        mpf("1e-9"),
        mpf(1),
        fpar(k, 1) / (ar * x),
        increasing=True,
    )
    pt = fpar(k, 1) / (ar * fpar(k, me))
    ms = bisect(lambda m: ptr(k, m), mpf(1), mpf(100), pt, increasing=False)
    return ("shock", fmt(k, ar, x, ms, arat(k, ms), me, pt))


def gas_rows(k: Real, ars: list[Real]) -> list[tuple[str, str]]:
    """Return gas rows."""
    rows = []
    crit = (2 / (k + 1)) ** (k / (k - 1))
    rows.extend(
        (
            ("critical", fmt(k, crit)),
            ("choked_param", fmt(k, fpar(k, 1))),
        )
    )
    rows.extend(("param", fmt(k, m, fpar(k, m))) for m in (mpf("0.3"), mpf("2.5")))
    for ar in ars:
        r1, r2, r3, _m3 = ratios(k, ar)
        rows.append(("ratios", fmt(k, ar, r1, r2, r3)))
        rows.extend(
            ("cf", fmt(k, ar, amb, cf(k, ar, amb))) for amb in (mpf(0), r3, mpf("0.05"))
        )
        top = (1 + r1) / 2 if r1 * mpf("1.01") > 1 else r1 * mpf("1.01")
        rows.extend(
            ("regime", fmt(k, ar, x, code))
            for (x, code) in (
                (top, 0),
                ((r1 + r2) / 2, 1),
                ((r2 + r3) / 2, 2),
                (r3, 3),
                (r3 / 2, 4),
            )
        )
        rows.extend(
            shock_row(k, ar, r2 + (r1 - r2) * w) for w in (mpf("0.3"), mpf("0.7"))
        )
    return rows


def flow_rows() -> list[tuple[str, str]]:
    """Return flow rows."""
    rows = []
    for k, t0, r in (
        (mpf("1.2"), 3000, 400),
        (mpf("1.4"), 300, mpf("287.05")),
        (mpf("1.67"), 2500, 2077),
    ):
        cstar = sqrt(r * t0) / fpar(k, 1)
        rows.extend(
            (
                ("cstar", fmt(t0, k, r, cstar)),
                ("isp", fmt(mpf("1.5"), cstar, mpf("1.5") * cstar / G0)),
            )
        )
    k, r, a, p0, t0 = mpf("1.4"), mpf("287.05"), mpf("0.001"), mpf(10) ** 6, mpf(300)
    rows.append(
        ("choked_mdot", fmt(a, p0, t0, k, r, a * p0 * fpar(k, 1) / sqrt(r * t0)))
    )
    crit = (2 / (k + 1)) ** (k / (k - 1))
    for x in (mpf("0.8"), mpf("0.6"), mpf("0.5"), mpf("0.2")):
        m = mpf(1) if x <= crit else sqrt(2 / (k - 1) * (x ** (-(k - 1) / k) - 1))
        md = a * p0 * fpar(k, m) / sqrt(r * t0) * mpf("0.9")
        rows.append(
            ("discharge", fmt(a, p0, t0, x * p0, k, r, mpf("0.9"), md, int(x <= crit)))
        )
    return rows


def main(path: Path) -> None:
    """Run the generator or checker."""
    rows = []
    ars = [mpf(x) for x in ("1.001", "1.5", "2", "5", "10", "100")]
    for x in ("1.1", "1.2", "1.3", "1.4", "1.5", "1.67"):
        rows.extend(gas_rows(mpf(x), ars))
    rows.append(shock_row(mpf("1.4"), mpf(2), mpf("0.7")))
    rows.extend(flow_rows())
    with Path(path).open("w") as fh:
        fh.write(
            "# Made by tools/oracle/gen_nozzle.py (mpmath, 30 digits). Do not edit by hand.\n"
        )
        fh.writelines(name + "\t" + body + "\n" for name, body in rows)
    print(len(rows), "rows")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
