"""Fresh points for the families omitted from recheck 4; no crate calls.

Uses the independent mpmath relations already registered in tools/oracle/.
Every argument is rounded to binary32 before evaluation at 50 decimal digits.
"""

import importlib
from collections.abc import Callable
from typing import TYPE_CHECKING

import mpmath as mp

# mpmath builds its numeric class dynamically; use the oracle annotation pattern.
if TYPE_CHECKING:
    from typing import Any as MPFloat
else:
    MPFloat = mp.mpf

Row = Callable[[str, list[float], object], None]
Round = Callable[[float], float]


def states(new_row: Row, r32: Round) -> None:
    """Evaluate fresh states, inverse targets and derivative-based uncertainties."""
    oracle = importlib.import_module("uncertain_reference")
    for g, mach, beta in ((1.375, 3.125, 0.4375), (1.3125, 4.25, 0.34375)):
        vals = list(map(r32, [g, mach, beta]))
        args = list(map(mp.mpf, vals))
        for index, fun in enumerate(oracle.refl_outputs()):
            new_row(f"reflection_{index}", vals, fun(*args))
        new_row(
            "end_wall_reflected_shock_pressure_ratio",
            vals[:2],
            oracle.end_wall(*args[:2]),
        )
    for raw in ((1.375, 3101.25, 1875.5, 537.25), (1.3125, 2257.5, 2950.25, 751.5)):
        vals = list(map(r32, raw))
        args = list(map(mp.mpf, vals))
        new_row("vibrational_isentropic_mach", vals, oracle.vib_mach(*args))
        new_row("vibrational_isentropic_pressure_ratio", vals, oracle.vib_pr(*args))
        vals[2] = r32(2.375)
        args = list(map(mp.mpf, vals))
        for label, fun in (
            ("p", oracle.vib_shock_p),
            ("rho", oracle.vib_shock_rho),
            ("t", oracle.vib_shock_t),
        ):
            new_row(f"vibrational_shock_{label}", vals, fun(*args))


def pipelines(new_row: Row, r32: Round) -> None:
    """Evaluate every pipeline formula at the rounded standard state."""
    pipeline = importlib.import_module("gen_pipeline")
    for formula in range(8):
        vals = list(
            map(
                r32,
                [
                    formula,
                    0.71875,
                    291.25,
                    172375.0,
                    0.3828125,
                    8725000.0,
                    2312500.0,
                    0.9375,
                    0.90625,
                    0.0000125,
                    289.125,
                    102125.0,
                ],
            )
        )
        keys = ["sg", "t", "length", "d", "p1", "p2", "z", "e", "mu"]
        state = dict(zip(keys, map(mp.mpf, vals[1:10]), strict=True))
        # The reference helper accepts the standard state as module constants.
        pipeline.__dict__["TS"], pipeline.__dict__["PS"] = map(mp.mpf, vals[10:])
        new_row("pipeline_flow", vals, pipeline.flow(formula, state))


def cones(new_row: Row, r32: Round) -> None:
    """Evaluate the independent Taylor-series cone solution (22 digits)."""
    oracle = importlib.import_module("uncertain_reference")
    for raw in ((1.375, 2.375, 0.6875), (1.3125, 3.125, 0.5625)):
        vals = list(map(r32, raw))
        state = oracle.tm_surface(*map(mp.mpf, vals))
        for index, value in enumerate(state):
            new_row(f"conical_{index}", vals, value)


def nozzles(new_row: Row, r32: Round) -> None:
    """Evaluate pressures in API tuple order, discharge and thrust."""
    oracle = importlib.import_module("uncertain_reference")
    for raw in (
        (1.375, 2.3125, 0.003125, 1825000.0, 581.25, 287.125),
        (1.3125, 3.1875, 0.001875, 2125000.0, 712.5, 296.25),
    ):
        k, ar, area, p0, t0, gas = map(r32, raw)
        gm, am = mp.mpf(k), mp.mpf(ar)
        ms = area_root(gm, am, supersonic=False)
        me = area_root(gm, am, supersonic=True)

        def pr(m: MPFloat, g: MPFloat = gm) -> MPFloat:
            """Return the static-to-total pressure ratio."""
            return (1 + (g - 1) * m * m / 2) ** (-g / (g - 1))

        ratios = [pr(ms), pr(me) * oracle.ns_p(gm, me), pr(me)]
        for index, value in enumerate(ratios):
            new_row(f"nozzle_pressure_{index}", [ar, k], value)
        pb = r32(0.078125)
        momentum = mp.sqrt(
            2
            * gm**2
            / (gm - 1)
            * (2 / (gm + 1)) ** ((gm + 1) / (gm - 1))
            * (1 - pr(me) ** ((gm - 1) / gm))
        )
        cf = momentum + (pr(me) - mp.mpf(pb)) * am
        new_row("thrust_coefficient", [ar, pb, k], cf)
        new_row(
            "thrust",
            [area, p0, r32(float(cf))],
            mp.mpf(area) * mp.mpf(p0) * mp.mpf(r32(float(cf))),
        )
        new_row(
            "specific_impulse",
            [r32(float(cf)), t0],
            mp.mpf(r32(float(cf))) * mp.mpf(t0) / mp.mpf("9.80665"),
        )
        for fraction in (0.3125, 0.9375):
            back = r32(p0 * fraction)
            cd = r32(0.96875)
            bp = max(mp.mpf(back) / mp.mpf(p0), (2 / (gm + 1)) ** (gm / (gm - 1)))
            flow = (
                mp.mpf(cd)
                * mp.mpf(area)
                * mp.mpf(p0)
                * mp.sqrt(
                    2
                    * gm
                    / (mp.mpf(gas) * mp.mpf(t0) * (gm - 1))
                    * (bp ** (2 / gm) - bp ** ((gm + 1) / gm))
                )
            )
            new_row("discharge_mass_flow", [area, p0, t0, back, k, gas, cd], flow)


def pipes(new_row: Row, r32: Round) -> None:
    """Find both pressure roots without a crate call."""
    for raw in (
        (1.375, 183125.0, 319.25, 125125.0, 287.125, 7.25),
        (1.3125, 287125.0, 307.75, 201125.0, 296.25, 12.5),
    ):
        vals = list(map(r32, raw))
        new_row("adiabatic_mass_flux", vals, adiabatic(list(map(mp.mpf, vals))))
    vals = list(map(r32, [197125.0, 317.25, 2.375, 291.25, 0.021875, 91.25, 0.09375]))
    new_row("isothermal_inlet_pressure", vals, inlet(list(map(mp.mpf, vals))))


def adiabatic(values: list[MPFloat]) -> MPFloat:
    """Solve the independent Fanno length and pressure equations simultaneously."""
    g, p1, temp, p2, gas, loss = values

    def fr(m: MPFloat) -> MPFloat:
        """Return the Fanno length to the sonic state."""
        return (1 - m * m) / (g * m * m) + (g + 1) / (2 * g) * mp.log(
            (g + 1) * m * m / (2 + (g - 1) * m * m)
        )

    def pressure(m: MPFloat) -> MPFloat:
        """Return static pressure relative to the sonic state."""
        return mp.sqrt((g + 1) / (2 + (g - 1) * m * m)) / m

    m1, _m2 = mp.findroot(
        lambda x, y: (fr(x) - fr(y) - loss, pressure(y) / pressure(x) - p2 / p1),
        (mp.mpf("0.15"), mp.mpf("0.25")),
    )
    return p1 * m1 * mp.sqrt(g / (gas * temp))


def inlet(values: list[MPFloat]) -> MPFloat:
    """Solve the independent integrated isothermal momentum equation."""
    p2, flux, temp, gas, friction, length, diameter = values
    loss = friction * length / diameter
    return mp.findroot(
        lambda p: (
            p * p - p2 * p2 - flux * flux * gas * temp * (loss + 2 * mp.log(p / p2))
        ),
        p2 * 2,
    )


def area_root(g: MPFloat, target: MPFloat, *, supersonic: bool) -> MPFloat:
    """Bracket each monotone area branch explicitly."""
    oracle = importlib.import_module("uncertain_reference")
    interval = (1, 20) if supersonic else (mp.mpf("1e-10"), 1)
    return mp.findroot(
        lambda m: oracle.iso_area(g, m) - target,
        interval,
        solver="bisect",
        maxsteps=500,
    )


def append_rows(new_row: Row, r32: Round) -> None:
    """Append every omitted family using independent oracle helpers."""
    for family in (
        states,
        pipelines,
        cones,
        nozzles,
        pipes,
        nozzle_uncertainties,
        state_uncertainties,
        inverse_uncertainties,
    ):
        family(new_row, r32)


def inverse_uncertainties(new_row: Row, r32: Round) -> None:
    """Differentiate both branches of the area and wave-angle roots independently."""
    oracle = importlib.import_module("uncertain_reference")
    for supersonic, label in ((False, "sub"), (True, "super")):
        vals = list(map(r32, [1.375, 2.3125]))
        sds = list(map(r32, [0.001375, 0.0023125]))
        fun = oracle.inv_area(sup=supersonic)
        new_row(
            f"uncertain_area_{label}",
            vals + sds,
            independent_sd(fun, list(map(mp.mpf, vals)), list(map(mp.mpf, sds))),
        )
    for strong, label in ((False, "weak"), (True, "strong")):
        vals = list(map(r32, [1.375, 3.125, 0.1875]))
        sds = list(map(r32, [0.001375, 0.003125, 0.0001875]))

        def root(g: MPFloat, m: MPFloat, th: MPFloat, *, strong: bool = strong) -> MPFloat:
            """Solve the independent theta-beta-M equation on the requested branch."""
            return oracle.wave_root(g, m, th, strong=strong)

        new_row(
            f"uncertain_wave_{label}",
            vals + sds,
            independent_sd(root, list(map(mp.mpf, vals)), list(map(mp.mpf, sds))),
        )


def nozzle_uncertainties(new_row: Row, r32: Round) -> None:
    """Differentiate the discharge and thrust formulas independently of Rust gradients."""
    k, back = mp.mpf("1.375"), mp.mpf("1612500")
    for name, raw in (
        ("discharge_mass_flow_u_std", [0.003125, 1825000.0, 581.25, 287.125, 0.96875]),
        ("thrust_u_std", [0.003125, 1825000.0, 1.53125]),
    ):
        vals = list(map(r32, raw))
        sds = [r32(x / 1000) for x in vals]
        fun = discharge_uncertain if name.startswith("discharge") else thrust_uncertain
        variance = sum(
            (
                mp.diff(
                    lambda x, i=i, vals=vals, fun=fun: fun(
                        [x if j == i else mp.mpf(v) for j, v in enumerate(vals)]
                    ),
                    mp.mpf(v),
                )
                * mp.mpf(sd)
            )
            ** 2
            for i, (v, sd) in enumerate(zip(vals, sds, strict=True))
        )
        args = vals + sds
        if name.startswith("discharge"):
            args += [float(back), float(k)]
        new_row(name, args, mp.sqrt(variance))


def discharge_uncertain(values: list[MPFloat]) -> MPFloat:
    """Subsonic discharge at fixed back pressure and k."""
    area, p0, temp, gas, cd = values
    k, back = mp.mpf("1.375"), mp.mpf("1612500")
    bp = back / p0
    return (
        cd
        * area
        * p0
        * mp.sqrt(
            2 * k / (gas * temp * (k - 1)) * (bp ** (2 / k) - bp ** ((k + 1) / k))
        )
    )


def thrust_uncertain(values: list[MPFloat]) -> MPFloat:
    """Thrust is the product of area, total pressure and coefficient."""
    return mp.fprod(values)


def state_uncertainties(new_row: Row, r32: Round) -> None:
    """Use high-precision central derivatives at exact binary32 inputs.

    The relative perturbation 1e-8 leaves 34 digits for cancellation at 50 digits;
    its second-order derivative error is about 1e-16 at these smooth interior states.
    """
    oracle = importlib.import_module("uncertain_reference")
    states = [
        ("reflection", [1.375, 3.125, 0.4375], oracle.refl_outputs()),
        (
            "vibration",
            [1.375, 3101.25, 2.375, 537.25],
            [oracle.vib_shock_p, oracle.vib_shock_rho, oracle.vib_shock_t],
        ),
        (
            "vibration_iso",
            [1.375, 3101.25, 1875.5, 537.25],
            [oracle.vib_mach, oracle.vib_pr],
        ),
        (
            "polar",
            [1.375, 3.125, 0.4375],
            [oracle.polar_u, oracle.polar_v, oracle.theta, oracle.polar_p],
        ),
    ]
    for family, raw, functions in states:
        vals = list(map(r32, raw))
        sds = [r32(v / 1000) for v in vals]
        for index, fun in enumerate(functions):
            value = independent_sd(fun, list(map(mp.mpf, vals)), list(map(mp.mpf, sds)))
            new_row(f"uncertain_{family}_{index}", vals + sds, value)


def independent_sd(fun: Callable, values: list[MPFloat], sds: list[MPFloat]) -> MPFloat:
    """Calculate a first-order standard deviation without the Rust derivatives."""
    variance = mp.mpf(0)
    for i, value in enumerate(values):
        step = value * mp.mpf("1e-8")
        hi, lo = values.copy(), values.copy()
        hi[i], lo[i] = value + step, value - step
        derivative = (fun(*hi) - fun(*lo)) / (2 * step)
        variance += (derivative * sds[i]) ** 2
    return mp.sqrt(variance)
