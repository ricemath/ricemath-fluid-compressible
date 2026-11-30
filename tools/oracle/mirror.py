"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs.

Each function here follows the method that the module doc of its Rust module states, step by
step, in the type of the file (numpy float64 or float32). The generator measures the largest
error of the mirror against the oracle and sets the tolerance factor k of each fixture row
from it (k = the smallest power of two at least 4 times that error, at least 16). This is not
code under test, and the crate does not call it.

Only the forward functions with a closed form have a mirror. The inverse functions use a
bracketing solver; their k is fixed (256) and not measured.
"""

import numpy as np


def _series_log1p_minus(u, D):
    """ln(1 + u) - u for |u| <= 1/4: the series -u^2/2 + u^3/3 - ... to the rounding."""
    eps = np.finfo(D).eps
    term = -u * u / D(2)
    s = term
    p = -u * u
    for n in range(3, 80):
        p = -p * u
        term = p / D(n)
        s = s + term
        if abs(term) <= eps * abs(s):
            break
    return s


def _pm_series(x, k, D):
    """sum over n >= 0 of (-1)^n (1 - k^-(n+1)) x^(2n+3) / (2n+3), for x <= 1/2."""
    eps = np.finfo(D).eps
    inv_k = D(1) / k
    kp = inv_k
    xp = x * x * x
    x2 = x * x
    s = D(0)
    sign = D(1)
    for n in range(0, 80):
        term = sign * (D(1) - kp) * xp / D(2 * n + 3)
        s = s + term
        if abs(term) <= eps * abs(s):
            break
        sign = -sign
        kp = kp * inv_k
        xp = xp * x2
    return s


def _q(g, m, D):
    # (gamma - 1) M^2 / 2, multiplied in this order: ((gamma - 1) * M) * M * 1/2.
    return (g - D(1)) * m * m * D(0.5)


def _ns_m2_of(g, mn, D):
    r = D(1) / (mn * mn)
    return np.sqrt((D(2) * r + (g - D(1))) / (D(2) * g - (g - D(1)) * r))


def _defl(g, m, s, c, D):
    num = D(2) * c * ((m * s - D(1)) * (m * s + D(1)))
    den = s * (m * m * (g + (c - s) * (c + s)) + D(2))
    return np.arctan2(num, den)


def _obl_special(g, m, D, sonic):
    """Wave angle and deflection at the maximum deflection or at the sonic point."""
    one = D(1)
    x = m * m
    w = (m - one) * (m + one)
    if sonic:
        root = np.sqrt((g + one) * (((g + one) * x - D(2) * (D(3) - g)) * x + g + D(9)))
        a = (D(3) * g - one) * x + (D(3) - g)
    else:
        root = np.sqrt((g + one) * (((g + one) * x + D(8) * (g - one)) * x + D(16)))
        a = (D(3) * g - one) * x + D(4)
    frac = D(2) * ((g - one) * x + D(2)) / (a + root)
    om = w * frac / x  # 1 - sin^2(beta) = cos^2(beta)
    s2 = one - om
    beta = np.arctan2(np.sqrt(s2), np.sqrt(om))
    ms1 = w * (one - frac)  # M^2 sin^2(beta) - 1
    theta = np.arctan2(D(2) * np.sqrt(om) * ms1, np.sqrt(s2) * (x * ((g - one) + D(2) * om) + D(2)))
    return beta, theta


def mirror(name, D, *a):
    """The value of `name` by the stated method in type D (np.float64 or np.float32)."""
    with np.errstate(all="ignore"):
        return _mirror(name, D, *[D(v) for v in a])


def _mirror(name, D, *a):
    one, half = D(1), D(0.5)
    if name == "mach_angle":
        (m,) = a
        if m <= D(2):
            return np.arctan2(one, np.sqrt((m - one) * (m + one)))
        return np.arcsin(one / m)
    if name == "prandtl_meyer_max_angle":
        (g,) = a
        k = (g + one) / (g - one)
        return D(np.pi / 2) * (np.sqrt(k) - one)
    g = a[0]
    if name.startswith("oblique_shock_"):
        m = a[1]
        if name == "oblique_shock_deflection":
            b = a[2]
            return _defl(g, m, np.sin(b), np.cos(b), D)
        if name == "oblique_shock_downstream_mach":
            b = a[2]
            s, c = np.sin(b), np.cos(b)
            mn = m * s
            rn = one / (mn * mn)
            delta = np.arctan2(s * ((g - one) + D(2) * rn), c * (g + one))  # beta - theta
            return _ns_m2_of(g, mn, D) / np.sin(delta)
        sonic = "sonic" in name
        beta, theta = _obl_special(g, m, D, sonic)
        return theta if name.endswith("deflection") else beta
    m = a[1]
    q = _q(g, m, D)
    w = (m - one) * (m + one)
    if name == "isentropic_temperature_ratio":
        return one + q
    if name == "isentropic_pressure_ratio":
        return np.exp(g / (g - one) * np.log1p(q))
    if name == "isentropic_density_ratio":
        return np.exp(np.log1p(q) / (g - one))
    if name in ("isentropic_area_ratio", "fanno_total_pressure_ratio"):
        d = (g - one) * w / (g + one)
        e = (g + one) / ((g - one) * D(2))
        return np.exp(e * np.log1p(d) - np.log(m))
    if name == "normal_shock_mach":
        return _ns_m2_of(g, m, D)
    if name == "normal_shock_pressure_ratio":
        return one + D(2) * g / (g + one) * w
    if name == "normal_shock_density_ratio":
        r = one / (m * m)
        return (g + one) / ((g - one) + D(2) * r)
    if name == "normal_shock_temperature_ratio":
        r = one / (m * m)
        av = D(2) * g * m - (g - one) / m
        bv = ((g - one) + D(2) * r) / ((g + one) * (g + one))
        return (av * bv) * m
    if name == "normal_shock_total_pressure_ratio":
        if m < D(1e6):
            av = D(2) * w / (D(2) + (g - one) * m * m)
        else:
            r = one / (m * m)
            av = D(2) * (one - r) / (D(2) * r + (g - one))
        bv = D(2) * g * w / (g + one)
        return np.exp(g / (g - one) * np.log1p(av) - np.log1p(bv) / (g - one))
    if name == "normal_shock_pitot_ratio":
        r = one / (m * m)
        qq = ((g - one) + D(2) * r) / (D(4) * g - D(2) * (g - one) * r)
        f = (D(2) * g * m * m - (g - one)) / (g + one)
        return np.exp(g / (g - one) * np.log1p((g - one) * qq)) * f
    if name == "prandtl_meyer_angle":
        x = np.sqrt(w)
        k = (g + one) / (g - one)
        if x <= half:
            return _pm_series(x, k, D)
        sk = np.sqrt(k)
        return sk * np.arctan(x / sk) - np.arctan(x)
    c = (g + one) * half
    h = (g - one) * half
    if name == "fanno_temperature_ratio":
        return c / (one + q)
    if name == "fanno_pressure_ratio":
        return np.sqrt(c / (one + q)) / m
    if name == "fanno_density_ratio":
        return np.sqrt((one / (m * m) + h) / c)
    if name == "fanno_velocity_ratio":
        return np.sqrt(c / (one / (m * m) + h))
    if name == "fanno_friction_parameter":
        r = one / (m * m)
        if m <= D(1e4):
            u = w / (one + q)
            wr = w / (m * m)
        else:
            u = (one - r) / (r + h)
            wr = one - r
        if abs(u) <= D(0.25):
            return (g + one) / (D(2) * g) * _series_log1p_minus(u, D) + u * wr / g
        ln_ratio = np.log(c) - np.log(r + h)  # ln(1 + u)
        return ((g + one) * ln_ratio - u * ((g - one) + D(2) * r)) / (D(2) * g)
    if name == "rayleigh_pressure_ratio":
        return (g + one) / (one + g * m * m)
    if name == "rayleigh_temperature_ratio":
        t = (g + one) / (one / m + g * m)
        return t * t
    if name == "rayleigh_density_ratio":
        return (one / (m * m) + g) / (g + one)
    if name == "rayleigh_velocity_ratio":
        return (g + one) / (one / (m * m) + g)
    if name == "rayleigh_total_temperature_ratio":
        if m <= one:
            den = one + g * m * m
            return D(2) * (g + one) * m * m * (one + q) / (den * den)
        r = one / (m * m)
        return D(2) * (g + one) * (r + h) / ((r + g) * (r + g))
    if name == "rayleigh_total_pressure_ratio":
        p = (g + one) / (one + g * m * m)
        x = g / (g - one) * np.log1p((g - one) * w / (g + one))
        return np.exp(x + np.log(p))
    raise KeyError(name)
