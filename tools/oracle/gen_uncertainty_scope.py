"""Generate the public uncertainty inventory and 50-digit seam calculations.

Run: python3 tools/oracle/gen_uncertainty_scope.py
No library function is called. Formula transitions are evaluated independently
with mpmath; input-domain boundaries are distinguished from two-sided seams.
"""

import re
from collections.abc import Callable
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
from conical_seams import cone_seams, output

# mpmath creates the numeric class and its arithmetic methods dynamically.
# Preserve the runtime annotation; its static package metadata is incomplete.
if TYPE_CHECKING:
    from typing import Any as MPFloat
else:
    MPFloat = mp.mpf


ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 50
assert mp.mp.dps == 50
G = mp.mpf("1.4")
ONE = mp.mpf(1)


def pressure(g: MPFloat, m: MPFloat) -> MPFloat:
    """Return the normal shock stagnation-pressure ratio."""
    a = 2 * (m * m - 1) / (2 + (g - 1) * m * m)
    b = 2 * g * (m * m - 1) / (g + 1)
    return mp.exp((g * mp.log1p(a) - mp.log1p(b)) / (g - 1))


def fanno(m: MPFloat) -> MPFloat:
    """Fanno friction length in Mach coordinates."""
    return (1 - m * m) / (G * m * m) + (G + 1) / (2 * G) * mp.log(
        (G + 1) * m * m / (2 + (G - 1) * m * m)
    )


def series(u: MPFloat, eps: MPFloat) -> MPFloat:
    """Evaluate the finite remainder series, evaluated in 50-digit arithmetic."""
    power, total = -u * u, -u * u / 2
    for n in range(3, 81):
        power = -power * u
        term = power / n
        total += term
        if abs(term) <= eps * abs(total):
            break
    return total


def pm_series(m: MPFloat, eps: MPFloat) -> MPFloat:
    """Evaluate the finite Prandtl-Meyer series at a fixed precision threshold."""
    k = (G + 1) / (G - 1)
    x = mp.sqrt((m - 1) * (m + 1))
    total, kp, xp = mp.mpf(0), 1 / k, x**3
    for n in range(80):
        term = (1 - kp) * xp / (2 * n + 3)
        total += term
        if abs(term) <= eps * abs(total):
            break
        kp /= k
        xp *= -x * x
    return total


def pm(m: MPFloat) -> MPFloat:
    """Return the closed Prandtl-Meyer angle."""
    k = mp.sqrt((G + 1) / (G - 1))
    x = mp.sqrt(m * m - 1)
    return k * mp.atan(x / k) - mp.atan(x)


def rayleigh(m: MPFloat) -> MPFloat:
    """Rayleigh stagnation-temperature ratio."""
    return 2 * (G + 1) * m * m * (1 + (G - 1) * m * m / 2) / (1 + G * m * m) ** 2


def theta(b: MPFloat) -> MPFloat:
    """Oblique deflection at Mach 2."""
    return mp.atan2(
        2 / mp.tan(b) * (4 * mp.sin(b) ** 2 - 1), 4 * (G + mp.cos(2 * b)) + 2
    )


def fmt(v: MPFloat) -> str:
    """Format a measured high-precision value, retaining small nonzero steps."""
    return str(mp.nstr(v, 12))


measurements = []


def seam(
    name: str,
    coordinate: str,
    x: MPFloat,
    left: Callable[[MPFloat], MPFloat],
    right: Callable[[MPFloat], MPFloat],
) -> None:
    """Compute step and both formula derivatives at the exact switch coordinate."""
    sigma = mp.mpf("0.001")
    step = right(x) - left(x)
    sl, sr = mp.diff(left, x), mp.diff(right, x)
    result = "corner" if abs(step) <= sigma / 100 else "jump"
    measurements.append(
        f"| {name} | {coordinate} = {fmt(x)} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {result} |"
    )


for bits in (24, 53):
    eps = mp.mpf(2) ** (1 - bits)
    seam(
        f"P{bits}",
        "M",
        mp.sqrt(mp.mpf("1.25")),
        lambda m, eps=eps: pm_series(m, eps),
        pm,
    )
    for sign in (-1, 1):
        u0 = mp.mpf(sign) / 4
        m0 = mp.sqrt((1 + u0) / (1 - u0 * (G - 1) / 2))

        def left(m: MPFloat, eps: MPFloat = eps) -> MPFloat:
            """Evaluate the left relation."""
            u = (m * m - 1) / (1 + (G - 1) * m * m / 2)
            return (G + 1) / (2 * G) * series(u, eps) + u * (m * m - 1) / (G * m * m)

        seam(
            f"F{bits}{'-' if sign < 0 else '+'}",
            "M (abs(u)=1/4)",
            m0,
            left if sign > 0 else fanno,
            fanno if sign > 0 else left,
        )
    x0 = eps * eps

    def inverse_temperature(r: MPFloat) -> MPFloat:
        """Evaluate the inverse temperature relation."""
        # Solve the quadratic in M² without cancellation on the subsonic branch.
        a = r * G * G - (G * G - 1)
        b = 2 * r * G - 2 * (G + 1)
        return mp.sqrt(2 * r / (-b + mp.sqrt(b * b - 4 * a * r)))

    seam(
        f"R{bits}",
        "ratio (epsilon squared)",
        x0,
        lambda r: mp.sqrt(r) / mp.sqrt(2 * (G + 1)),
        inverse_temperature,
    )
seam(
    "A",
    "M",
    mp.mpf(2),
    lambda m: mp.atan2(1, mp.sqrt((m - 1) * (m + 1))),
    lambda m: mp.asin(1 / m),
)
seam(
    "R",
    "M",
    ONE,
    rayleigh,
    lambda m: 2 * (G + 1) * (1 / (m * m) + (G - 1) / 2) / (1 / (m * m) + G) ** 2,
)
seam(
    "N-M",
    "M",
    mp.mpf("1e6"),
    lambda m: pressure(G, m),
    lambda m: mp.exp(
        (
            G * mp.log1p(2 * (1 - 1 / (m * m)) / (2 / (m * m) + G - 1))
            - mp.log1p(2 * G * (m * m - 1) / (G + 1))
        )
        / (G - 1)
    ),
)


def small_g(g: MPFloat) -> MPFloat:
    """Evaluate the small g relation."""
    m = mp.mpf(2)
    av = 2 * (m * m - 1) / (2 + (g - 1) * m * m)
    q = 2 * (m * m - 1) * (g + 1 / (m * m)) / (g + 1) ** 2
    return mp.exp(mp.log1p(av) - mp.log1p((g - 1) * q) / (g - 1))


seam("N-g", "gamma at M=2", mp.mpf("1.01"), small_g, lambda g: pressure(g, mp.mpf(2)))
seam("F-M", "M", mp.mpf("1e4"), fanno, fanno)
bmax = mp.findroot(lambda b: mp.diff(theta, b), (mp.mpf(1), mp.mpf("1.2")))
seam("O-peak", "beta at M=2", bmax, theta, theta)
seam(
    "O-sonic-clamp",
    "beta at M=2",
    mp.pi / 6,
    lambda _b: ONE,
    lambda b: 1 + 2 * G / (G + 1) * (4 * mp.sin(b) ** 2 - 1),
)

measurements.extend(cone_seams())

# Finite search quantization bounds, independent of output evaluation.
for digits in (24, 53):
    grid = mp.pi / 2 / mp.mpf(2) ** digits
    measurements.append(
        f"| C-inverse-{digits} | cone_angle at fixed gas and Mach | "
        f"<= {fmt(grid)} (grid bound) | 0 between decisions | "
        "0 between decisions | corner |"
    )
# At an ordinary attached maximum, measure physical curvature by centered differences.
# The 500-cell case supplies a representative numerical peak. It does not certify
# extreme or thin-cone inputs, where the source already disclaims accuracy.
low, high = mp.pi / 6, mp.pi / 2
rho = mp.mpf("0.6180339887498949")
for _iteration in range(40):
    left_beta = high - rho * (high - low)
    right_beta = low + rho * (high - low)
    if output(left_beta, 500, -1)[0] < output(right_beta, 500, -1)[0]:
        low = left_beta
    else:
        high = right_beta
peak_beta = (low + high) / 2
center = output(peak_beta, 500, -1)[0]
delta = mp.mpf("0.000001")
left_cone = output(peak_beta - delta, 500, -1)[0]
right_cone = output(peak_beta + delta, 500, -1)[0]
width = (mp.pi / 2 - mp.pi / 6) * rho**40
curvature = abs((left_cone - 2 * center + right_cone) / (delta * delta))
measurements.append(
    f"| C-peak-40 | beta = {fmt(peak_beta)} | "
    f"~ {fmt(curvature * width * width)} (local estimate) | "
    f"{fmt((center - left_cone) / delta)} | "
    f"{fmt((right_cone - center) / delta)} | corner (local) |"
)

limits = {
    "isentropic_mach_from_area_ratio": "ratio >= 1; caller selects subsonic or supersonic",
    "fanno_mach_from_friction_parameter": (
        "value >= 0; supersonic value < ((g+1)/(2g)) ln((g+1)/(g-1))-1/g"
    ),
    "fanno_mach_from_total_pressure_ratio": "ratio >= 1; caller selects subsonic or supersonic",
    "fanno_mach_from_temperature_ratio": "0 < ratio <= (g+1)/2; upper endpoint gives M=0",
    "fanno_mach_from_pressure_ratio": "ratio > 0",
    "rayleigh_mach_from_total_temperature_ratio": (
        "0 <= ratio <= 1 subsonic; 1-1/g² < ratio <= 1 supersonic"
    ),
    "rayleigh_mach_from_total_pressure_ratio": (
        "1 <= ratio <= (g+1)(2/(g+1))^(g/(g-1)) subsonic; ratio >= 1 supersonic"
    ),
    "rayleigh_mach_from_pressure_ratio": "0 < ratio <= g+1 (compared to exact sum)",
    "normal_shock_mach_from_density_ratio": "1 <= ratio < (g+1)/(g-1)",
    "normal_shock_mach_from_total_pressure_ratio": "0 < ratio <= 1",
    "normal_shock_mach_from_downstream_mach": "sqrt((g-1)/(2g)) < mach2 <= 1",
    "prandtl_meyer_angle": "M >= 1",
    "prandtl_meyer_max_angle": "g > 1",
    "prandtl_meyer_mach": "0 <= nu < (pi/2)(sqrt((g+1)/(g-1))-1)",
    "expansion_fan_mach": "M >= 1; turn >= 0; nu(M)+turn < nu_max",
    "mach_angle": "M >= 1",
    "oblique_shock_wave_angle": "M >= 1; 0 <= theta <= theta_max(g,M); branch weak or strong",
    "oblique_shock_regular_reflection": (
        "M >= 1; mu <= incident_beta <= pi/2; intermediate M >= 1; turn <="
        " attached maximum of second shock"
    ),
    "conical_shock_flow_taylor_maccoll": "M >= 1; mu <= beta <= pi/2; a cone surface must be found",
    "conical_shock_max_cone_angle_taylor_maccoll": "M > 1; a positive attached cone must be found",
    "conical_shock_wave_angle_taylor_maccoll": (
        "M > 1; 0 < cone_angle <= computed maximum; branch weak or strong"
    ),
    "vibrational_gamma": "theta_v > 0; temperature > 0",
    "vibrational_isentropic_mach": "theta_v > 0; 0 < temperature <= total_temperature",
    "vibrational_isentropic_pressure_ratio": "theta_v > 0; 0 < temperature <= total_temperature",
    "vibrational_normal_shock": "theta_v > 0; M >= 1; temperature > 0",
}
seams = {
    "oblique_shock_wave_angle": (
        "theta=0 explicit branch answers; O-peak inverse singularity; inherits A at M=2"
    ),
    "prandtl_meyer_angle": "P24/P53; M=1 endpoint (zero angle, right slope 0)",
    "prandtl_meyer_mach": "inherits P24/P53 through inversion; nu=0 endpoint, infinite right slope",
    "expansion_fan_mach": "inherits P24/P53 in forward and inverse; zero-turn endpoint",
    "mach_angle": "A; M=1 endpoint, right slope -infinity",
    "normal_shock_total_pressure_ratio": "N-M, N-g; M=1 endpoint",
    "normal_shock_mach_from_total_pressure_ratio": (
        "inherits N-M/N-g through inverse; ratio=1 endpoint, infinite slope magnitude"
    ),
    "fanno_friction_parameter": "F24-/F24+/F53-/F53+, F-M; M=1 minimum (slope 0)",
    "fanno_mach_from_friction_parameter": (
        "inherits F seams through inverse; value=0 joins regimes at M=1 "
        "with opposite infinite slopes"
    ),
    "fanno_total_pressure_ratio": (
        "M=1 minimum, value=1 and slope=0; identical isentropic-area formula"
    ),
    "fanno_mach_from_total_pressure_ratio": (
        "ratio=1 joins regimes at M=1 with opposite infinite slopes"
    ),
    "isentropic_mach_from_area_ratio": "ratio=1 joins regimes at M=1 with opposite infinite slopes",
    "isentropic_area_ratio": "M=1 minimum, value=1 and slope=0",
    "rayleigh_temperature_ratio": "M=1/sqrt(g) smooth maximum, step=0 and both slopes=0",
    "rayleigh_total_temperature_ratio": "R; M=1 maximum, value=1 and slope=0",
    "rayleigh_mach_from_total_temperature_ratio": (
        "R24/R53; inverse of R; ratio=1 joins branches with opposite infinite slopes"
    ),
    "rayleigh_total_pressure_ratio": "M=1 minimum, value=1 and slope=0",
    "rayleigh_mach_from_total_pressure_ratio": (
        "ratio=1 joins regimes at M=1 with opposite infinite slopes; Mach-"
        "zero endpoint correction E"
    ),
    "normal_shock_mach_from_density_ratio": (
        "near excluded upper asymptote: denominator <= (g+1)*epsilon "
        "selects compensated expression E"
    ),
    "rayleigh_mach_from_pressure_ratio": (
        "exact upper-endpoint comparison E; zero-M endpoint has infinite slope magnitude"
    ),
    "vibrational_normal_shock": (
        "M=1 endpoint returns (1,1,1); physical right derivative, no left domain"
    ),
}

text = """# Uncertainty scope of the plain Rust API

Generated by `tools/oracle/gen_uncertainty_scope.py`; regenerate with
`python3 tools/oracle/gen_uncertainty_scope.py`. The inventory reads the public
functions in `src/`; it includes the high-speed modules, batch macros and Float
methods. No new uncertain-number API is defined here.

All real inputs must be finite. Unless absent from the signature, `g = gamma > 1`.
Angles are radians; `mu = asin(1/M)`. A finite mathematical input can still produce
`NoValue` on overflow or `NoConvergence` in a solver. The bounds below describe
successful mathematical domains, not promises to avoid those errors.

A seam is a formula switch, clamp, extremum or choice of physical branch. A domain
edge has no value or slope on the invalid side: it is not a two-sided jump.
An explicit enum branch is fixed during propagation; never interpolate its code.
For numerical classification use a typical output standard deviation of 0.001
in the output's units (ratios, Mach or radians); the 1% step threshold is 0.00001.
Actual caller standard deviations vary: reclassify if smaller. Here “corner”
means the requested step test passes, even when the slopes also match (smooth).
Each record component needs its own standard deviation.

## Public function inventory

| Function | Scope | Successful input limits beyond the common rules | Seams and source |
|---|---|---|---|
"""
for path in sorted((ROOT / "src").glob("*.rs")):
    source = path.read_text()
    for match in re.finditer(r"^pub fn (\w+)([^\{]*)\{", source, re.MULTILINE):
        name, signature = match.groups()
        if path.name != "nozzle.rs" and name.endswith(("_u", "_propagate")):
            continue  # uncertainty forms of a listed function, not inventory rows
        line = source[: match.start()].count("\n") + 1
        if name == "batch_kernel":
            text += (
                f"| `{name}` | "
                f"Out of scope: helper returning a kernel name | "
                f"build and CPU selection | "
                f"[{path.name}](../src/{path.name}#L{line}) |\n"
            )
            continue
        if path.name == "nozzle.rs":
            text += (
                f"| `{name}` | "
                f"Out of scope: Rust-only module; the _u forms are in the module "
                f"and the other languages follow | "
                f"positive areas, pressures and temperatures; gamma > 1 | "
                f"Choking limit pb/p0 = (2/(k+1))^(k/(k-1)): slope continuous, "
                f"curvature jumps; regime limits r1, r2, r3; "
                f"[{path.name}](../src/{path.name}#L{line}) |\n"
            )
            continue
        bound = limits.get(name)
        if bound is None:
            if name.startswith(("isentropic_mach_from_", "normal_shock_mach_from_")):
                bound = "ratio >= 1"
            elif name.startswith(("oblique_shock_", "shock_polar_")):
                bound = "M >= 1" + (
                    "; mu <= beta <= pi/2" if "beta:" in signature else ""
                )
            elif name.startswith(("normal_shock_", "end_wall_")):
                bound = "M >= 1"
            elif name in (
                "isentropic_area_ratio",
                "fanno_pressure_ratio",
                "fanno_friction_parameter",
                "fanno_total_pressure_ratio",
                "rayleigh_density_ratio",
            ):
                bound = "M > 0"
            else:
                bound = "M >= 0"
        transition = seams.get(name, "Domain edges only")
        if name.startswith(("oblique_shock_", "shock_polar_")):
            transition += (
                "; O-peak / attached limit; Mach-angle domain edge; inherits A "
                "where mu is evaluated"
            )
        if (
            name.startswith("shock_polar_")
            or name == "oblique_shock_regular_reflection"
        ):
            transition += "; O-sonic-clamp of normal Mach to 1"
        if name.startswith("conical_"):
            transition = (
                "C: RK event-cell switch, root refinement, peak search and "
                "weak/strong attachment; inherits oblique boundary checks"
            )
        text += (
            f"| `{name}` | "
            f"In scope | "
            f"{bound} | "
            f"{transition}; [{path.name}](../src/{path.name}#L{line}) |\n"
        )
    if path.name == "batch.rs":
        for name in re.findall(r"batch_relation!\(\s*(\w+)", source):
            text += (
                f"| `{name}` | "
                f"Out of scope: arrays and batch operation | "
                f"equal slice lengths | "
                f"[batch.rs](../src/batch.rs) |\n"
            )
    if path.name == "float.rs":
        trait = source.split("pub trait Float:")[1].split("#[inline]")[0]
        for name in re.findall(r"    fn (\w+)\(", trait):
            text += (
                f"| `Float::{name}` | "
                f"Out of scope: arithmetic/conversion helper | "
                f"Float contract | "
                f"[float.rs](../src/float.rs) |\n"
            )

text += """
## Formula switch calculations at 50 decimal digits

The generator evaluates both formulas at the stated seam and differentiates each
formula with `mpmath.diff`. Gamma is exactly 1.4 unless the coordinate is gamma;
then Mach is 2. “Step” means right minus left in increasing coordinate order.
P and F use the actual 80-term cap and type-dependent stopping rule, without
binary rounding at each arithmetic operation. R24/R53 compare the small-ratio
approximation to the cancellation-free quadratic inverse. These calculations
measure formula mismatch, not the last-bit effects of libm or the root solver.

| Seam | Coordinate | Value step | Left slope | Right slope | Result at typical std_dev=0.001 |
|---|---|---:|---:|---:|---|
"""
text += "\n".join(measurements) + "\n"
text += """
The F series stopping count is held by the strict threshold in a neighbourhood
of each reported switch; `mpmath.diff` differentiates that selected polynomial.
At a change of series term count the dropped tail is bounded by the first omitted
term divided by `1-abs(u)` (F) or `1-x²` (P). This is a numerical step, rather than
a new physical regime. With the stated ordinary uncertainty it is a corner;
near-zero caller uncertainty must use a rounding-aware method instead.

## Branches, endpoints and inherited seams

The isentropic area, Fanno total pressure, Rayleigh total pressure and Rayleigh
total temperature relations are smooth at M=1. Their values are 1 and both Mach
slopes are 0; the step is 0 (corner at the stated standard deviation). Their
inverses meet at M=1 with step 0 and infinite, opposite one-sided slopes in the
ratio coordinate. This is a conditioning singularity: a first-order standard
deviation is not reliable there, even though the step rule says corner.
Rayleigh static temperature also has a smooth maximum at M=1/sqrt(g), with
step 0 and both slopes 0. It has no inverse API. All other forward relations
retain one analytic formula across the sonic state unless a switch is listed.

At O-peak the weak and strong oblique-wave solutions meet with step 0 at the
same beta, with +infinity and -infinity slopes in theta. The measured zero
beta slope in the table explains this inverse singularity. At theta=0 the
explicit weak/strong answers equal mu and pi/2. With gamma=1.4 and M=2, their
right slopes d(beta)/d(theta) are 0.8 and -0.6, respectively (from the inverse
of the deflection derivative). There is no valid negative-theta side.
A switch of enum branch away from attachment generally changes the value;
it is a discrete selection, not a real uncertain input. No table interpolation
or empirical gas table occurs in these implementations.

E denotes compensated endpoint arithmetic, not a new constitutive formula.
The density inverse switches between algebraically equal denominators near
its excluded asymptote: exact step 0 and equal slopes, diverging at the excluded
endpoint. The Rayleigh pressure inverse uses the exact sum g+1 when testing
the zero-M endpoint. Its value tends to 0 and its slope tends to -infinity;
the invalid side has no value. The Rayleigh total-pressure inverse can clamp
to M=0 when the rounded forward endpoint is just below the exact endpoint.
The mathematical limit is 0 with infinite slope magnitude. The binary gap is
precision and input dependent; a fixed 50-digit real calculation cannot measure
that platform-independent floating-point gap as a universal number.

C denotes numerical seams of the Taylor-Maccoll algorithm, not a tabulated gas
law. The marcher uses 4000 steps in f64 and 500 in f32; it detects the first
cell with nonnegative transverse velocity, then refines that cell for the
mantissa-bit count. Crossing a cell boundary changes the integration trace.
The peak search takes 40 golden-section steps; the inverse then takes a
mantissa-bit count of bisections. These finite algorithms do not define a
single analytic left/right formula at all their trace switches. The attached
maximum joins weak and strong branches; beyond it there is no valid value.
Thin cones and near-detachment inputs need propagation through the full solve.
C500/C4000 measure an event-cell boundary near beta=0.7 at gamma=1.4, M=2.
The boundary is found at 50 digits with the transverse velocity zero at a fixed
cell edge. The adjacent event traces share that edge state, so their step is
exactly zero in real arithmetic. One-sided slopes use a beta increment of
1e-14, including all three ConeFlow components. The full RK4 march is repeated
for each side. These are representative event-cell measurements, not bounds
on every search decision for every possible input.
C-inverse-24/53 bound a step of the ideal finite inverse on a monotone branch.
The bound assumes the computed forward branch stays monotone, with the peak
held fixed; it does not cover numerical nonmonotonicity in difficult states.
Bisection at fixed gas, Mach and branch selects beta on a uniform
grid of width at most (pi/2)/2^digits. Both slopes with respect to cone angle
are zero within each open decision cell. This numerical staircase meets the
corner threshold at typical std_dev=0.001, in both types. It is not the
physical inverse derivative, which diverges at attachment.
C-peak-40 locates the maximum on the 500-step grid at the stated gas and Mach,
using the same 40-iteration search structure with independent 50-digit math.
The final bracket width is (pi/3)*rho^40, where rho is the source search factor.
The step estimate is absolute local curvature times the squared bracket width;
it is a local estimate, not a bound outside this ordinary state. Slopes are
one-sided secants at beta increments of 1e-6. The near-zero physical slopes
explain why a small jump in the selected peak location changes the maximum
cone angle much less than it changes the peak location. Extreme gases, thin
cones and nearly detached states need a full distributional solve; none of
these representative measurements guarantee linear propagation there.

The vibrational shock has an explicit M=1 identity endpoint, with no left
domain. Its pressure, density and temperature components follow a nontrivial
energy root for M>1. The energy bisection has no empirical regime or table.
The vibrational isentropic Mach reaches 0 at equal temperatures with an
infinite slope in temperature drop. Pressure ratio reaches 1 smoothly there.
All positive-temperature oscillator formulas remain analytic inside the domain.
Iteration termination, bracket growth, compensated log range reduction and
floating-point overflow/underflow also affect computed uncertainty at numerical
resolution. They do not supply additional physical branches.

## Reproduction and limitations

`tests/plain_api_unchanged.rs::uncertainty_table_covers_public_functions` compares
this table with declarations read from the source, including macro batch names
and Float methods. `plain_signatures_and_result_bits_are_unchanged` pins three
ordinary states of each scalar function and every numeric record component in
both precisions. It does not assert differentiability or accuracy of uncertainty
propagation. The existing independent mathematical tests retain that role.
"""
# Compute zero-turn inverse slopes rather than inserting rounded constants.
text = text.replace(
    "0.8 and -0.6",
    f"{fmt(1 / mp.diff(theta, mp.pi / 6))} and {fmt(1 / mp.diff(theta, mp.pi / 2))}",
)
(ROOT / "docs/uncertainty-scope.md").write_text(text)
print(
    "wrote uncertainty scope and",
    len(measurements),
    "50-digit formula seam measurements",
)
