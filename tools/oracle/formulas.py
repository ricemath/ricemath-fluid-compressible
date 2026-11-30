"""The oracle of the fixtures: routes O, S and X of every function of the plan.

Route O: the closed form of each relation in mpmath (70 digits, at least 60 correct), or for
an inverse function the root of the route O forward function, found by a bracketing solver
in mpmath.
Route S: a second calculation in mpmath that does not use the closed form of route O:
- isentropic flow: the energy equation for T0/T, the integral of cp dT / T (mpmath.quad) for
  p0/p, the gas law for rho0/rho, and the mass flux rho V for A/A*;
- normal shock: the mass, momentum and energy equations; the velocity ratio is the second
  root of their quadratic (sum of the roots minus the known root u1);
- oblique shock: the normal-shock route S on the normal component, the tangential velocity
  kept; the maximum deflection by a root of d(theta)/d(beta) (mpmath.diff); the sonic point
  by a root of M2 - 1; the wave angle from the deflection by the cubic in sin^2(beta), solved
  with sympy (nroots, 60 digits);
- Prandtl-Meyer: mpmath.quad of the defining integral;
- Fanno flow: energy and mass equations, the friction parameter by mpmath.quad of the Fanno
  differential relation;
- Rayleigh flow: momentum, mass and energy equations;
- inverse functions: Newton steps (mpmath.diff) on the forward function from a different
  start (the root times 1 + 1e-8), and the residual of the forward function at the root.
Route X: numpy float64 of the textbook form of each formula (forward functions), or
scipy.optimize.brentq on that form (inverse functions): a coarse check only.

No code of another gas-dynamics library was read or copied: the formulas are written from
the gas-dynamics equations (PROVENANCE.md).
"""

import mpmath as mp
import numpy as np
import scipy.optimize
import sympy

mp.mp.dps = 70
PI2 = mp.pi / 2


class NoValue(Exception):
    """The inputs are valid, but no value exists (the function must return NoValue)."""


def mpf(v):
    return mp.mpf(float(v)) if not isinstance(v, mp.mpf) else v


# ----------------------------------------------------------------------------------------
# Solvers in mpmath (route O of the inverse functions, and route S helpers)

def mp_bisect(f, lo, hi, iters=260):
    """Root of f in [lo, hi] (f(lo), f(hi) of opposite signs) by bisection to 70 digits."""
    flo = f(lo)
    if flo == 0:
        return lo
    fhi = f(hi)
    if fhi == 0:
        return hi
    if (flo > 0) == (fhi > 0):
        raise NoValue("no sign change")
    for _ in range(iters):
        mid = (lo + hi) / 2
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
        if hi - lo <= abs(hi) * mp.mpf(10) ** -68:
            break
    return (lo + hi) / 2


def mp_solve(f, lo, hi):
    """Root of f in [lo, hi]: mpmath anderson with the bracket, checked; bisection else."""
    try:
        x = mp.findroot(f, (lo, hi), solver="anderson", tol=mp.mpf(10) ** -66, maxsteps=400)
        if lo <= x <= hi and abs(f(x)) <= mp.mpf(10) ** -55 * (1 + abs(f(lo)) + abs(f(hi))):
            return x
    except (ValueError, ZeroDivisionError):
        pass
    return mp_bisect(f, lo, hi)


def invert(fwd, v, lo, hi, grow=None):
    """Mach (or angle) in [lo, hi] with fwd(m) = v, fwd monotonic there.

    grow 'up': hi doubles until the value is passed; 'down': lo halves.
    """
    def g(m):
        return fwd(m) - v
    if grow == "up":
        for _ in range(4000):
            if (g(lo) > 0) != (g(hi) > 0) or g(hi) == 0:
                break
            lo, hi = hi, hi * 2
        else:
            raise NoValue("no value up to the growth limit")
    elif grow == "down":
        for _ in range(4000):
            if (g(lo) > 0) != (g(hi) > 0) or g(lo) == 0:
                break
            lo, hi = lo / 2, lo
        else:
            raise NoValue("no value down to the growth limit")
    if (g(lo) > 0) == (g(hi) > 0) and g(lo) != 0 and g(hi) != 0:
        raise NoValue("value outside the range of the branch")
    return mp_solve(g, lo, hi)


def secant_from(fwd, v, start):
    """Route S of an inverse function: Newton steps (mpmath.diff) from another start."""
    x = start
    for _ in range(60):
        d = mp.diff(fwd, x)
        step = (fwd(x) - v) / d
        x = x - step
        if abs(step) <= mp.mpf(10) ** -55 * (abs(x) + abs(v / d)):
            return x
    raise ValueError("Newton steps did not converge")


# ----------------------------------------------------------------------------------------
# Isentropic flow

def iso_t(g, m):
    return 1 + (g - 1) / 2 * m * m


def iso_p(g, m):
    return iso_t(g, m) ** (g / (g - 1))


def iso_rho(g, m):
    return iso_t(g, m) ** (1 / (g - 1))


def iso_a(g, m):
    return (2 / (g + 1) * iso_t(g, m)) ** ((g + 1) / (2 * (g - 1))) / m


def iso_t_s(g, m):
    # Energy: cp T0 = cp T + V^2 / 2 with T = 1, R = 1, cp = g / (g - 1), V^2 = g M^2.
    cp = g / (g - 1)
    return 1 + g * m * m / (2 * cp)


def iso_p_s(g, m):
    # Isentropic: d(ln p) = (cp / R) dT / T, integrated from T to T0 (T = 1).
    cp = g / (g - 1)
    t0 = iso_t_s(g, m)
    if t0 == 1:
        return mp.mpf(1)
    pts = [mp.mpf(1)]
    while pts[-1] * 16 < t0:
        pts.append(pts[-1] * 16)
    return mp.exp(mp.quad(lambda t: cp / t, pts + [t0]))


def iso_rho_s(g, m):
    return iso_p_s(g, m) / iso_t_s(g, m)


def mass_flux_s(g, m):
    # rho V at fixed stagnation state (p0 = rho0 = T0 = 1, R = 1).
    tr, pr = iso_t_s(g, m), iso_p_s(g, m)
    t, p = 1 / tr, 1 / pr
    return p / t * m * mp.sqrt(g * t)


def iso_a_s(g, m):
    return mass_flux_s(g, 1) / mass_flux_s(g, m)


# ----------------------------------------------------------------------------------------
# Normal shock

def ns_m2(g, m):
    return mp.sqrt((2 + (g - 1) * m * m) / (2 * g * m * m - (g - 1)))


def ns_p(g, m):
    return 1 + 2 * g / (g + 1) * (m * m - 1)


def ns_rho(g, m):
    return (g + 1) * m * m / (2 + (g - 1) * m * m)


def ns_t(g, m):
    return ns_p(g, m) / ns_rho(g, m)


def ns_p0(g, m):
    return (ns_rho(g, m)) ** (g / (g - 1)) * ((g + 1) / (2 * g * m * m - (g - 1))) ** (1 / (g - 1))


def ns_pitot(g, m):
    return ns_p0(g, m) * iso_p(g, m)


def ns_state_s(g, m):
    """State behind a normal shock from the conservation equations (p1 = rho1 = 1)."""
    u1 = m * mp.sqrt(g)
    a = -(g + 1) / (2 * (g - 1))
    b = g / (g - 1) * (1 + u1 * u1) / u1
    u2 = -b / a - u1  # the root other than u1 (sum of the roots of the quadratic)
    rho2 = u1 / u2
    p2 = 1 + u1 * u1 - u1 * u2
    return u1, u2, rho2, p2


def ns_m2_s(g, m):
    _, u2, rho2, p2 = ns_state_s(g, m)
    return u2 / mp.sqrt(g * p2 / rho2)


def ns_p_s(g, m):
    return ns_state_s(g, m)[3]


def ns_rho_s(g, m):
    return ns_state_s(g, m)[2]


def ns_t_s(g, m):
    _, _, rho2, p2 = ns_state_s(g, m)
    return p2 / rho2


def ns_p0_s(g, m):
    p2 = ns_p_s(g, m)
    return p2 * iso_p_s(g, ns_m2_s(g, m)) / iso_p_s(g, m)


def ns_pitot_s(g, m):
    return ns_p_s(g, m) * iso_p_s(g, ns_m2_s(g, m))


# ----------------------------------------------------------------------------------------
# Oblique shock

def mach_angle(m):
    return mp.asin(1 / m)


def mach_angle_s(m):
    if m == 1:
        return PI2
    return mp.atan(1 / mp.sqrt(m * m - 1))


def obl_defl(g, m, b, strict=True):
    if strict and m * mp.sin(b) < 1:
        raise NoValue("wave angle below the Mach angle")
    num = 2 * mp.cot(b) * (m * m * mp.sin(b) ** 2 - 1)
    den = m * m * (g + mp.cos(2 * b)) + 2
    return mp.atan(num / den)


def obl_defl_s(g, m, b, strict=True):
    mn = m * mp.sin(b)
    if strict and mn < 1:
        raise NoValue("wave angle below the Mach angle")
    u1, u2, _, _ = ns_state_s(g, mn)
    return b - mp.atan(mp.tan(b) * u2 / u1)


def obl_m2(g, m, b):
    mn = m * mp.sin(b)
    if mn < 1:
        raise NoValue("wave angle below the Mach angle")
    return ns_m2(g, mn) / mp.sin(b - obl_defl(g, m, b))


def obl_m2_s(g, m, b):
    mn = m * mp.sin(b)
    if mn < 1:
        raise NoValue("wave angle below the Mach angle")
    u1, u2, rho2, p2 = ns_state_s(g, mn)
    w = m * mp.cos(b) * mp.sqrt(g)
    return mp.sqrt(u2 * u2 + w * w) / mp.sqrt(g * p2 / rho2)


def obl_beta_max(g, m):
    m2 = m * m
    s = ((g + 1) * m2 - 4 + mp.sqrt((g + 1) * ((g + 1) * m2 * m2 + 8 * (g - 1) * m2 + 16))) / (4 * g * m2)
    return mp.asin(mp.sqrt(s))


def obl_theta_max(g, m):
    if m == 1:
        return mp.mpf(0)
    return obl_defl(g, m, obl_beta_max(g, m))


def obl_beta_max_s(g, m):
    if m == 1:
        return PI2
    f = lambda b: mp.diff(lambda bb: obl_defl_s(g, m, bb, strict=False), b)
    return mp_solve(f, mach_angle_s(m), PI2)


def obl_theta_max_s(g, m):
    if m == 1:
        return mp.mpf(0)
    return obl_defl_s(g, m, obl_beta_max_s(g, m))


def obl_beta_sonic(g, m):
    m2 = m * m
    s = ((g + 1) * m2 - (3 - g) + mp.sqrt((g + 1) * ((g + 1) * m2 * m2 - 2 * (3 - g) * m2 + g + 9))) / (4 * g * m2)
    return mp.asin(mp.sqrt(s))


def obl_theta_sonic(g, m):
    if m == 1:
        return mp.mpf(0)
    return obl_defl(g, m, obl_beta_sonic(g, m))


def obl_beta_sonic_s(g, m):
    if m == 1:
        return PI2
    return mp_solve(lambda b: obl_m2_s(g, m, b) - 1, mach_angle_s(m) * (1 + mp.mpf(10) ** -60), PI2)


def obl_theta_sonic_s(g, m):
    if m == 1:
        return mp.mpf(0)
    return obl_defl_s(g, m, obl_beta_sonic_s(g, m))


def obl_wave(g, m, theta, branch):
    if theta == 0:
        return mach_angle(m) if branch == "weak" else PI2
    bm = obl_beta_max(g, m)
    if theta > obl_defl(g, m, bm):
        raise NoValue("deflection above the maximum")
    if branch == "weak":
        return mp_solve(lambda b: obl_defl(g, m, b, False) - theta, mach_angle(m), bm)
    return mp_solve(lambda b: obl_defl(g, m, b, False) - theta, bm, PI2)


def obl_wave_s(g, m, theta, branch):
    """The cubic in s = sin^2(beta) from tan^2(theta) = 4 (1-s) (M^2 s - 1)^2 / (s D^2)."""
    if theta == 0:
        return mach_angle_s(m) if branch == "weak" else PI2
    s = sympy.Symbol("s")
    M = sympy.Rational(float(m)) if float(m) == m else sympy.Float(str(m), 70)
    G = sympy.Rational(float(g)) if float(g) == g else sympy.Float(str(g), 70)
    t = sympy.Float(mp.nstr(mp.tan(theta) ** 2, 68), 70)
    d = M ** 2 * (G + 1 - 2 * s) + 2
    poly = sympy.Poly(sympy.expand(t * s * d ** 2 - 4 * (1 - s) * (M ** 2 * s - 1) ** 2), s)
    roots = poly.nroots(n=65, maxsteps=400)
    betas = []
    for r in roots:
        r = complex(r) if not r.is_real else r
        if not getattr(r, "is_real", False):
            continue
        rv = mp.mpf(str(r))
        if rv <= 0 or rv > 1:
            continue
        b = mp.asin(mp.sqrt(rv))
        if m * m * rv < 1:
            continue
        if abs(obl_defl_s(g, m, b) - theta) <= mp.mpf(10) ** -40 * (1 + abs(theta)):
            betas.append(b)
    if len(betas) < 2:
        raise NoValue("cubic: fewer than two shock roots")
    betas.sort()
    return betas[0] if branch == "weak" else betas[-1]


# ----------------------------------------------------------------------------------------
# Prandtl-Meyer

def pm_nu(g, m):
    k = (g + 1) / (g - 1)
    x = mp.sqrt(m * m - 1)
    return mp.sqrt(k) * mp.atan(x / mp.sqrt(k)) - mp.atan(x)


def pm_nu_s(g, m):
    if m == 1:
        return mp.mpf(0)
    f = lambda q: mp.sqrt(q * q - 1) / (1 + (g - 1) / 2 * q * q) / q
    pts = [mp.mpf(1)]
    while pts[-1] * 4 < m:
        pts.append(pts[-1] * 4)
    return mp.quad(f, pts + [m])


def pm_nu_max(g):
    return PI2 * (mp.sqrt((g + 1) / (g - 1)) - 1)


def pm_nu_max_s(g):
    f = lambda q: mp.sqrt(q * q - 1) / (1 + (g - 1) / 2 * q * q) / q
    return mp.quad(f, [1, 2, 10, 1000, mp.inf])


def pm_mach(g, nu):
    if nu == 0:
        return mp.mpf(1)
    if nu >= pm_nu_max(g):
        raise NoValue("angle at or above the maximum")
    return invert(lambda m: pm_nu(g, m), nu, mp.mpf(1), mp.mpf(2), grow="up")


def expansion_mach(g, m1, turn):
    return pm_mach(g, pm_nu(g, m1) + turn)


# ----------------------------------------------------------------------------------------
# Fanno flow

def fanno_t(g, m):
    return (g + 1) / 2 / iso_t(g, m)


def fanno_p(g, m):
    return mp.sqrt((g + 1) / 2 / iso_t(g, m)) / m


def fanno_rho(g, m):
    return mp.sqrt(iso_t(g, m) / ((g + 1) / 2)) / m


def fanno_v(g, m):
    return m * mp.sqrt((g + 1) / 2 / iso_t(g, m))


def fanno_p0(g, m):
    return iso_a(g, m)


def fanno_fl(g, m):
    return (1 - m * m) / (g * m * m) + (g + 1) / (2 * g) * mp.log((g + 1) * m * m / (2 * iso_t(g, m)))


def fanno_state_s(g, m):
    # T0 = 1 (adiabatic); energy: T = T0 / (1 + V^2 / (2 cp T)) as the static temperature
    # of Mach m; mass flux rho V = 1; gas law p = rho T (R = 1).
    t = 1 / iso_t_s(g, m)
    v = m * mp.sqrt(g * t)
    if v == 0:
        return t, mp.inf, mp.inf, v, mp.inf
    rho = 1 / v
    p = rho * t
    return t, p, rho, v, p * iso_p_s(g, m)


def _fanno_ratio_s(g, m, i):
    return fanno_state_s(g, m)[i] / fanno_state_s(g, 1)[i]


def fanno_t_s(g, m):
    return _fanno_ratio_s(g, m, 0)


def fanno_p_s(g, m):
    return _fanno_ratio_s(g, m, 1)


def fanno_rho_s(g, m):
    return _fanno_ratio_s(g, m, 2)


def fanno_v_s(g, m):
    return _fanno_ratio_s(g, m, 3)


def fanno_p0_s(g, m):
    return _fanno_ratio_s(g, m, 4)


def fanno_fl_s(g, m):
    # 4 f dx / D = 2 (1 - M^2) / (g M^3 (1 + (g-1)/2 M^2)) dM, integrated from M to 1.
    if m == 1:
        return mp.mpf(0)
    f = lambda q: 2 * (1 - q * q) / (g * q ** 3 * (1 + (g - 1) / 2 * q * q))
    if m < 1:
        pts = [m] + [p for p in (mp.mpf("1e-6"), mp.mpf("1e-3"), mp.mpf("0.1")) if m < p] + [1]
        return mp.quad(f, pts)
    pts = [1] + [p for p in (mp.mpf(2), mp.mpf(10), mp.mpf(1000), mp.mpf(10) ** 6) if p < m] + [m]
    return -mp.quad(f, pts)


# ----------------------------------------------------------------------------------------
# Rayleigh flow

def ray_p(g, m):
    return (g + 1) / (1 + g * m * m)


def ray_t(g, m):
    return ((g + 1) * m / (1 + g * m * m)) ** 2


def ray_rho(g, m):
    return (1 + g * m * m) / ((g + 1) * m * m)


def ray_v(g, m):
    return (g + 1) * m * m / (1 + g * m * m)


def ray_t0(g, m):
    return 2 * (g + 1) * m * m * iso_t(g, m) / (1 + g * m * m) ** 2


def ray_p0(g, m):
    return ray_p(g, m) * (2 * iso_t(g, m) / (g + 1)) ** (g / (g - 1))


def ray_state_s(g, m):
    # Momentum: p + rho V^2 = p (1 + g M^2) = 1 + g (the value at M = 1 with p* = rho* = 1);
    # mass: rho V = sqrt(g); V = M a = M sqrt(g p / rho) gives V = M^2 g p / (rho V).
    p = (1 + g) / (1 + g * m * m)
    G = mp.sqrt(g)
    v = m * m * g * p / G
    if v == 0:
        return p, mp.mpf(0), mp.inf, mp.mpf(0), mp.mpf(0), p * iso_p_s(g, m)
    rho = G / v
    t = p / rho
    t0 = t + v * v * (g - 1) / (2 * g)
    return p, t, rho, v, t0, p * iso_p_s(g, m)


def _ray_ratio_s(g, m, i):
    return ray_state_s(g, m)[i] / ray_state_s(g, 1)[i]


def ray_p_s(g, m):
    return _ray_ratio_s(g, m, 0)


def ray_t_s(g, m):
    return _ray_ratio_s(g, m, 1)


def ray_rho_s(g, m):
    return _ray_ratio_s(g, m, 2)


def ray_v_s(g, m):
    return _ray_ratio_s(g, m, 3)


def ray_t0_s(g, m):
    return _ray_ratio_s(g, m, 4)


def ray_p0_s(g, m):
    return _ray_ratio_s(g, m, 5)


# ----------------------------------------------------------------------------------------
# Route X: numpy float64 of the textbook forms

def np_forward(name):
    f64 = np.float64

    def iso_t_np(g, m):
        return 1 + (g - 1) / 2 * m * m

    table = {
        "isentropic_temperature_ratio": iso_t_np,
        "isentropic_pressure_ratio": lambda g, m: iso_t_np(g, m) ** (g / (g - 1)),
        "isentropic_density_ratio": lambda g, m: iso_t_np(g, m) ** (1 / (g - 1)),
        "isentropic_area_ratio": lambda g, m: (2 / (g + 1) * iso_t_np(g, m)) ** ((g + 1) / (2 * (g - 1))) / m,
        "normal_shock_mach": lambda g, m: np.sqrt((2 + (g - 1) * m * m) / (2 * g * m * m - (g - 1))),
        "normal_shock_pressure_ratio": lambda g, m: 1 + 2 * g / (g + 1) * (m * m - 1),
        "normal_shock_density_ratio": lambda g, m: (g + 1) * m * m / (2 + (g - 1) * m * m),
        "normal_shock_temperature_ratio": lambda g, m: (1 + 2 * g / (g + 1) * (m * m - 1)) * (2 + (g - 1) * m * m) / ((g + 1) * m * m),
        "normal_shock_total_pressure_ratio": lambda g, m: ((g + 1) * m * m / (2 + (g - 1) * m * m)) ** (g / (g - 1)) * ((g + 1) / (2 * g * m * m - (g - 1))) ** (1 / (g - 1)),
        "normal_shock_pitot_ratio": lambda g, m: ((g + 1) ** 2 * m * m / (4 * g * m * m - 2 * (g - 1))) ** (g / (g - 1)) * (1 - g + 2 * g * m * m) / (g + 1),
        "oblique_shock_deflection": lambda g, m, b: np.arctan(2 / np.tan(b) * (m * m * np.sin(b) ** 2 - 1) / (m * m * (g + np.cos(2 * b)) + 2)),
        "prandtl_meyer_angle": lambda g, m: np.sqrt((g + 1) / (g - 1)) * np.arctan(np.sqrt((g - 1) / (g + 1) * (m * m - 1))) - np.arctan(np.sqrt(m * m - 1)),
        "prandtl_meyer_max_angle": lambda g: np.pi / 2 * (np.sqrt((g + 1) / (g - 1)) - 1),
        "mach_angle": lambda m: np.arcsin(1 / m),
        "fanno_temperature_ratio": lambda g, m: (g + 1) / 2 / iso_t_np(g, m),
        "fanno_pressure_ratio": lambda g, m: np.sqrt((g + 1) / 2 / iso_t_np(g, m)) / m,
        "fanno_density_ratio": lambda g, m: np.sqrt(iso_t_np(g, m) / ((g + 1) / 2)) / m,
        "fanno_velocity_ratio": lambda g, m: m * np.sqrt((g + 1) / 2 / iso_t_np(g, m)),
        "fanno_total_pressure_ratio": lambda g, m: (2 / (g + 1) * iso_t_np(g, m)) ** ((g + 1) / (2 * (g - 1))) / m,
        "fanno_friction_parameter": lambda g, m: (1 - m * m) / (g * m * m) + (g + 1) / (2 * g) * np.log((g + 1) * m * m / (2 * iso_t_np(g, m))),
        "rayleigh_pressure_ratio": lambda g, m: (g + 1) / (1 + g * m * m),
        "rayleigh_temperature_ratio": lambda g, m: ((g + 1) * m / (1 + g * m * m)) ** 2,
        "rayleigh_density_ratio": lambda g, m: (1 + g * m * m) / ((g + 1) * m * m),
        "rayleigh_velocity_ratio": lambda g, m: (g + 1) * m * m / (1 + g * m * m),
        "rayleigh_total_temperature_ratio": lambda g, m: 2 * (g + 1) * m * m * iso_t_np(g, m) / (1 + g * m * m) ** 2,
        "rayleigh_total_pressure_ratio": lambda g, m: (g + 1) / (1 + g * m * m) * (2 * iso_t_np(g, m) / (g + 1)) ** (g / (g - 1)),
    }
    def defl_np(g, m, b):
        return np.arctan(2 / np.tan(b) * (m * m * np.sin(b) ** 2 - 1) / (m * m * (g + np.cos(2 * b)) + 2))

    def m2_np(g, m, b):
        mn = m * np.sin(b)
        m2n = np.sqrt((1 + (g - 1) / 2 * mn * mn) / (g * mn * mn - (g - 1) / 2))
        return m2n / np.sin(b - defl_np(g, m, b))

    def beta_max_np(g, m):
        x = m * m
        return np.arcsin(np.sqrt(((g + 1) * x - 4 + np.sqrt((g + 1) * ((g + 1) * x * x + 8 * (g - 1) * x + 16))) / (4 * g * x)))

    def beta_sonic_np(g, m):
        x = m * m
        return np.arcsin(np.sqrt(((g + 1) * x - (3 - g) + np.sqrt((g + 1) * ((g + 1) * x * x - 2 * (3 - g) * x + g + 9))) / (4 * g * x)))

    table["oblique_shock_downstream_mach"] = m2_np
    table["oblique_shock_max_deflection_wave_angle"] = beta_max_np
    table["oblique_shock_max_deflection"] = lambda g, m: defl_np(g, m, beta_max_np(g, m))
    table["oblique_shock_sonic_wave_angle"] = beta_sonic_np
    table["oblique_shock_sonic_deflection"] = lambda g, m: defl_np(g, m, beta_sonic_np(g, m))
    f = table.get(name)
    if f is None:
        return None

    def run(*args):
        with np.errstate(all="ignore"):
            return float(f(*[f64(a) for a in args]))
    return run


def np_brentq(fwd, v, guess, lo_limit, hi_limit):
    """Route X of an inverse function: brentq in float64 near the oracle root (coarse)."""
    lo = max(lo_limit, guess * (1 - 1e-3)) if guess > 0 else lo_limit
    hi = min(hi_limit, guess * (1 + 1e-3) + 1e-300)
    try:
        with np.errstate(all="ignore"):
            return scipy.optimize.brentq(lambda m: fwd(m) - v, lo, hi, xtol=1e-300, rtol=4 * 2.0 ** -52)
    except (ValueError, RuntimeError, ZeroDivisionError, OverflowError):
        return None

