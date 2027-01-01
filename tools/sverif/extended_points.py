"""Fresh points for the families omitted from recheck 4; no crate calls.

Uses the independent mpmath relations already registered in tools/oracle/.
Every argument is rounded to binary32 before evaluation at 50 decimal digits.
"""

import importlib


def append_rows(new_row, r32, mp):
    """Evaluate fresh states, inverse targets and derivative-based uncertainties."""
    oracle = importlib.import_module("uncertain_reference")
    pipeline = importlib.import_module("gen_pipeline")
    for g, mach, beta in [(1.375, 3.125, 0.4375), (1.3125, 4.25, 0.34375)]:
        vals = list(map(r32, [g, mach, beta]))
        args = list(map(mp.mpf, vals))
        for index, fun in enumerate(oracle.refl_outputs()):
            new_row(f"reflection_{index}", vals, fun(*args))
        new_row("end_wall_reflected_shock_pressure_ratio", vals[:2], oracle.end_wall(*args[:2]))
    for raw in [(1.375, 3101.25, 1875.5, 537.25), (1.3125, 2257.5, 2950.25, 751.5)]:
        vals = list(map(r32, raw))
        args = list(map(mp.mpf, vals))
        new_row("vibrational_isentropic_mach", vals, oracle.vib_mach(*args))
        new_row("vibrational_isentropic_pressure_ratio", vals, oracle.vib_pr(*args))
        vals[2] = r32(2.375)
        args = list(map(mp.mpf, vals))
        for label, fun in [("p", oracle.vib_shock_p), ("rho", oracle.vib_shock_rho), ("t", oracle.vib_shock_t)]:
            new_row(f"vibrational_shock_{label}", vals, fun(*args))
    for formula in range(8):
        vals = list(map(r32, [formula, 0.71875, 291.25, 172375.0, 0.3828125,
                             8725000.0, 2312500.0, 0.9375, 0.90625, 0.0000125,
                             289.125, 102125.0]))
        keys = ["sg", "t", "length", "d", "p1", "p2", "z", "e", "mu"]
        state = dict(zip(keys, map(mp.mpf, vals[1:10]), strict=True))
        # The reference helper accepts the standard state as module constants.
        pipeline.TS, pipeline.PS = map(mp.mpf, vals[10:])
        new_row("pipeline_flow", vals, pipeline.flow(formula, state))
    for raw in [(1.375, 2.375, 0.6875), (1.3125, 3.125, 0.5625)]:
        vals = list(map(r32, raw))
        state = oracle.tm_surface(*map(mp.mpf, vals))
        for index, value in enumerate(state):
            new_row(f"conical_{index}", vals, value)
    for raw in [(1.375, 2.3125, 0.003125, 1825000.0, 581.25, 287.125),
                (1.3125, 3.1875, 0.001875, 2125000.0, 712.5, 296.25)]:
        k, ar, area, p0, t0, gas = map(r32, raw)
        gm, am = mp.mpf(k), mp.mpf(ar)
        ms = mp.findroot(lambda m: oracle.iso_area(gm, m) - am, (mp.mpf("1e-10"), 1), solver="bisect", maxsteps=500)
        me = mp.findroot(lambda m: oracle.iso_area(gm, m) - am, (1, 20), solver="bisect", maxsteps=500)
        pr = lambda m: (1 + (gm - 1) * m * m / 2) ** (-gm / (gm - 1))
        ratios = [pr(me), pr(ms), pr(me) * oracle.ns_p(gm, me)]
        for index, value in enumerate(ratios):
            new_row(f"nozzle_pressure_{index}", [ar, k], value)
        pb = r32(0.078125)
        momentum = mp.sqrt(2 * gm**2 / (gm - 1) * (2 / (gm + 1)) ** ((gm + 1) / (gm - 1))
                           * (1 - pr(me) ** ((gm - 1) / gm)))
        cf = momentum + (pr(me) - mp.mpf(pb)) * am
        new_row("thrust_coefficient", [ar, pb, k], cf)
        new_row("thrust", [area, p0, r32(float(cf))], mp.mpf(area) * mp.mpf(p0) * mp.mpf(r32(float(cf))))
        new_row("specific_impulse", [r32(float(cf)), t0], mp.mpf(r32(float(cf))) * mp.mpf(t0) / mp.mpf("9.80665"))
        for fraction in [0.3125, 0.9375]:
            back = r32(p0 * fraction)
            cd = r32(0.96875)
            bp = max(mp.mpf(back) / mp.mpf(p0), (2 / (gm + 1)) ** (gm / (gm - 1)))
            flow = mp.mpf(cd) * mp.mpf(area) * mp.mpf(p0) * mp.sqrt(
                2 * gm / (mp.mpf(gas) * mp.mpf(t0) * (gm - 1))
                * (bp ** (2 / gm) - bp ** ((gm + 1) / gm)))
            new_row("discharge_mass_flow", [area, p0, t0, back, k, gas, cd], flow)

    for raw in [(1.375, 183125.0, 319.25, 125125.0, 287.125, 7.25),
                (1.3125, 287125.0, 307.75, 201125.0, 296.25, 12.5)]:
        vals = list(map(r32, raw))
        g, p1, temp, p2, gas, loss = map(mp.mpf, vals)
        fr = lambda m: (1-m*m)/(g*m*m) + (g+1)/(2*g)*mp.log((g+1)*m*m/(2+(g-1)*m*m))
        pressure = lambda m: mp.sqrt((g+1)/(2+(g-1)*m*m))/m
        m1, m2 = mp.findroot(lambda x, y: (fr(x)-fr(y)-loss, pressure(y)/pressure(x)-p2/p1),
                             (mp.mpf("0.15"), mp.mpf("0.25")))
        new_row("adiabatic_mass_flux", vals, p1*m1*mp.sqrt(g/(gas*temp)))
    for raw in [(197125.0, 317.25, 2.375, 291.25, 0.021875, 91.25, 0.09375)]:
        vals = list(map(r32, raw))
        p2, flux, temp, gas, friction, length, diameter = map(mp.mpf, vals)
        loss = friction*length/diameter
        p1 = mp.findroot(lambda p: p*p-p2*p2-flux*flux*gas*temp*(loss+2*mp.log(p/p2)), p2*2)
        new_row("isothermal_inlet_pressure", vals, p1)
