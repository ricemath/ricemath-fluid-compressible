"""Reference values for src/nozzle.rs: mpmath (30 digits) with its own bisection root finder.

Shares no code with the crate. Writes tests/data/nozzle_reference.tsv (do not edit by hand):
    python3 -I tools/oracle/gen_nozzle.py tests/data/nozzle_reference.tsv
Each row: name, then input fields, then expected fields, tab separated.
Relations are derived from mass flow = density * speed * area with the isentropic relations.
"""
import sys
from mpmath import mp, mpf, sqrt

mp.dps = 30
G0 = mpf("9.80665")


def fpar(k, m):
    return sqrt(k) * m * (1 + (k - 1) / 2 * m * m) ** (-(k + 1) / (2 * (k - 1)))


def pr(k, m):  # p/p0
    return (1 + (k - 1) / 2 * m * m) ** (-k / (k - 1))


def arat(k, m):
    return (1 / m) * ((2 / (k + 1)) * (1 + (k - 1) / 2 * m * m)) ** ((k + 1) / (2 * (k - 1)))


def ptr(k, m):
    return ((k + 1) * m * m / ((k - 1) * m * m + 2)) ** (k / (k - 1)) * (
        (k + 1) / (2 * k * m * m - (k - 1))
    ) ** (1 / (k - 1))


def bisect(f, lo, hi, target, increasing):
    """Own root finder: f(x) = target on [lo, hi], f monotone."""
    for _ in range(300):
        mid = (lo + hi) / 2
        if (f(mid) < target) == increasing:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def machs(k, ar):
    sub = bisect(lambda m: arat(k, m), mpf("1e-9"), mpf(1), ar, False)
    sup = bisect(lambda m: arat(k, m), mpf(1), mpf(100), ar, True)
    return sub, sup


def ratios(k, ar):
    m1, m3 = machs(k, ar)
    r1, r3 = pr(k, m1), pr(k, m3)
    r2 = r3 * (1 + 2 * k / (k + 1) * (m3 * m3 - 1))
    return r1, r2, r3, m3


def cf(k, ar, amb):
    r1, r2, r3, m3 = ratios(k, ar)
    mom = fpar(k, 1) * m3 * sqrt(k) * (1 + (k - 1) / 2 * m3 * m3) ** (-mpf(1) / 2)
    return mom + (r3 - amb) * ar


def fmt(*v):
    return "\t".join(mp.nstr(x, 25) if not isinstance(x, (str, int)) else str(x) for x in v)


def main(path):
    rows = []
    ks = [mpf(x) for x in ("1.1", "1.2", "1.3", "1.4", "1.5", "1.67")]
    ars = [mpf(x) for x in ("1.001", "1.5", "2", "5", "10", "100")]
    for k in ks:
        crit = (2 / (k + 1)) ** (k / (k - 1))
        rows.append(("critical", fmt(k, crit)))
        rows.append(("choked_param", fmt(k, fpar(k, 1))))
        for m in (mpf("0.3"), mpf("2.5")):
            rows.append(("param", fmt(k, m, fpar(k, m))))
        for ar in ars:
            r1, r2, r3, m3 = ratios(k, ar)
            rows.append(("ratios", fmt(k, ar, r1, r2, r3)))
            for amb in (mpf(0), r3, mpf("0.05")):
                rows.append(("cf", fmt(k, ar, amb, cf(k, ar, amb))))
            top = (1 + r1) / 2 if r1 * mpf("1.01") > 1 else r1 * mpf("1.01")
            for x, code in ((top, 0), ((r1 + r2) / 2, 1), ((r2 + r3) / 2, 2), (r3, 3), (r3 / 2, 4)):
                rows.append(("regime", fmt(k, ar, x, code)))
            for w in (mpf("0.3"), mpf("0.7")):
                x = r2 + (r1 - r2) * w
                target = fpar(k, 1) / (ar * x)
                me = bisect(lambda m: fpar(k, m) / pr(k, m), mpf("1e-9"), mpf(1), target, True)
                pt = fpar(k, 1) / (ar * fpar(k, me))
                ms = bisect(lambda m: ptr(k, m), mpf(1), mpf(100), pt, False)
                rows.append(("shock", fmt(k, ar, x, ms, arat(k, ms), me, pt)))
    k, ar, x = mpf("1.4"), mpf(2), mpf("0.7")
    me = bisect(lambda m: fpar(k, m) / pr(k, m), mpf("1e-9"), mpf(1), fpar(k, 1) / (ar * x), True)
    pt = fpar(k, 1) / (ar * fpar(k, me))
    ms = bisect(lambda m: ptr(k, m), mpf(1), mpf(100), pt, False)
    rows.append(("shock", fmt(k, ar, x, ms, arat(k, ms), me, pt)))
    for k, t0, r in ((mpf("1.2"), 3000, 400), (mpf("1.4"), 300, mpf("287.05")), (mpf("1.67"), 2500, 2077)):
        cstar = sqrt(r * t0) / fpar(k, 1)
        rows.append(("cstar", fmt(t0, k, r, cstar)))
        rows.append(("isp", fmt(mpf("1.5"), cstar, mpf("1.5") * cstar / G0)))
    k, r, a, p0, t0 = mpf("1.4"), mpf("287.05"), mpf("0.001"), mpf(10) ** 6, mpf(300)
    rows.append(("choked_mdot", fmt(a, p0, t0, k, r, a * p0 * fpar(k, 1) / sqrt(r * t0))))
    for x in (mpf("0.8"), mpf("0.6"), mpf("0.5"), mpf("0.2")):
        crit = (2 / (k + 1)) ** (k / (k - 1))
        if x <= crit:
            m = mpf(1)
        else:
            m = sqrt(2 / (k - 1) * (x ** (-(k - 1) / k) - 1))
        rows.append(("discharge", fmt(a, p0, t0, x * p0, k, r, mpf("0.9"), a * p0 * fpar(k, m) / sqrt(r * t0) * mpf("0.9"), int(x <= crit))))
    with open(path, "w") as fh:
        fh.write("# Made by tools/oracle/gen_nozzle.py (mpmath, 30 digits). Do not edit by hand.\n")
        for name, body in rows:
            fh.write(name + "\t" + body + "\n")
    print(len(rows), "rows")


if __name__ == "__main__":
    main(sys.argv[1])
