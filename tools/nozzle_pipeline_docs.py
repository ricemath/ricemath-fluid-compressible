"""Describe nozzle, compression and pipeline functions for binding generators.

Plain words, inputs, results and example values of the nozzle, compressor and pipeline
functions.

Read by r/tools/generate.py. Source of the call lists:
capi/include/ricemath_fluid_compressible_nozzle_pipeline.h.

"""

# name: (plain words, [(arg, unit, meaning)], result text, example args)
P = "pascal"
K = "kelvin"
N = "no unit"
SPEC = {
    "nozzle_mass_flow_parameter": (
        (
            "Gives the flow per unit area, scaled by the stagnation "
            "state, at one Mach number in a nozzle."
        ),
        [("mach", N, "The Mach number."), ("k", N, "The ratio of specific heats.")],
        "one number: the mass flow parameter (no unit).",
        [0.3, 1.1],
    ),
    "nozzle_choked_flow_parameter": (
        "Gives the largest value of the mass flow parameter, which is the value at Mach 1.",
        [("k", N, "The ratio of specific heats.")],
        "one number: the choked flow parameter (no unit).",
        [1.1],
    ),
    "nozzle_mass_flow": (
        "Tells you the mass flow of gas through a nozzle section of known area and Mach number.",
        [
            ("area", "square metre", "The flow area."),
            ("mach", N, "The Mach number at that area."),
            ("p0", P, "The stagnation pressure."),
            ("t0", K, "The stagnation temperature."),
            ("k", N, "The ratio of specific heats."),
            ("r", "J/(kg K)", "The gas constant of the gas."),
        ],
        "one number: the mass flow in kg/s.",
        [0.001, 1.0, 1e6, 300, 1.4, 287.05],
    ),
    "nozzle_choked_mass_flow": (
        "Tells you the largest mass flow that a nozzle throat can pass, when the flow is choked.",
        [
            ("throat_area", "square metre", "The throat area."),
            ("p0", P, "The stagnation pressure."),
            ("t0", K, "The stagnation temperature."),
            ("k", N, "The ratio of specific heats."),
            ("r", "J/(kg K)", "The gas constant of the gas."),
        ],
        "one number: the choked mass flow in kg/s.",
        [0.001, 1e6, 300, 1.4, 287.05],
    ),
    "nozzle_throat_area_for_mass_flow": (
        "Tells you the throat area that passes a given mass flow when the flow is choked.",
        [
            ("mdot", "kg/s", "The mass flow."),
            ("p0", P, "The stagnation pressure."),
            ("t0", K, "The stagnation temperature."),
            ("k", N, "The ratio of specific heats."),
            ("r", "J/(kg K)", "The gas constant of the gas."),
        ],
        "one number: the throat area in square metres.",
        [2.333355315510635, 1e6, 300, 1.4, 287.05],
    ),
    "nozzle_critical_pressure_ratio": (
        "Gives the pressure ratio p / p0 at which the flow in a nozzle reaches Mach 1.",
        [("k", N, "The ratio of specific heats.")],
        "one number: the critical pressure ratio (no unit).",
        [1.1],
    ),
    "nozzle_thrust_coefficient": (
        (
            "Gives the thrust coefficient of a nozzle from its area "
            "ratio and the ambient pressure ratio."
        ),
        [
            ("area_ratio", N, "The exit area over the throat area."),
            (
                "ambient_pressure_ratio",
                N,
                "The ambient pressure over the chamber pressure.",
            ),
            ("k", N, "The ratio of specific heats."),
        ],
        "one number: the thrust coefficient (no unit).",
        [2.0, 0.01, 1.4],
    ),
    "nozzle_thrust": (
        "Gives the thrust from the throat area, the chamber pressure and the thrust coefficient.",
        [
            ("throat_area", "square metre", "The throat area."),
            ("p0", P, "The chamber pressure."),
            ("coefficient", N, "The thrust coefficient."),
        ],
        "one number: the thrust in newtons.",
        [0.001, 1e6, 1.5],
    ),
    "nozzle_characteristic_velocity": (
        "Gives the characteristic velocity c* of a chamber from its temperature and gas.",
        [
            ("t0", K, "The chamber temperature."),
            ("k", N, "The ratio of specific heats."),
            ("r", "J/(kg K)", "The gas constant of the gas."),
        ],
        "one number: c* in m/s.",
        [3000, 1.2, 400],
    ),
    "nozzle_specific_impulse": (
        "Gives the specific impulse from the thrust coefficient and the characteristic velocity.",
        [
            ("thrust_coefficient", N, "The thrust coefficient."),
            ("characteristic_velocity", "m/s", "The characteristic velocity c*."),
        ],
        "one number: the specific impulse in seconds.",
        [1.5, 1689.117138066511],
    ),
    "nozzle_discharge_mass_flow": (
        (
            "Tells you the mass flow of a nozzle for a given back "
            "pressure, with a discharge coefficient, and says if it is "
            "choked."
        ),
        [
            ("area", "square metre", "The throat area."),
            ("p0", P, "The stagnation pressure."),
            ("t0", K, "The stagnation temperature."),
            ("back_pressure", P, "The pressure after the nozzle."),
            ("k", N, "The ratio of specific heats."),
            ("r", "J/(kg K)", "The gas constant of the gas."),
            ("discharge_coefficient", N, "The discharge coefficient."),
        ],
        "a list of 2 numbers: the mass flow in kg/s and the choked flag (1 or 0).",
        [0.001, 1e6, 300, 8e5, 1.4, 287.05, 0.9],
    ),
    "nozzle_pressure_ratios": (
        (
            "Gives three characteristic pressure ratios of a "
            "converging-diverging nozzle of a given area ratio."
        ),
        [
            ("area_ratio", N, "The exit area over the throat area."),
            ("k", N, "The ratio of specific heats."),
        ],
        (
            "a list of 3 numbers: the pressure ratios r1, r2 and r3 (no "
            "unit), as the C header defines them."
        ),
        [2.0, 1.4],
    ),
    "nozzle_shock_location": (
        "Finds the normal shock inside the diverging part of a nozzle for a given back pressure.",
        [
            ("area_ratio", N, "The exit area over the throat area."),
            (
                "back_pressure_ratio",
                N,
                "The back pressure over the stagnation pressure.",
            ),
            ("k", N, "The ratio of specific heats."),
        ],
        (
            "a list of 4 numbers: the Mach number before the shock, the "
            "area ratio at the shock, the exit Mach number and the total "
            "pressure ratio across the shock. It is an error when the "
            "back pressure puts no shock in the nozzle."
        ),
        [2.0, 0.6, 1.4],
    ),
    "isothermal_work_compression": (
        "Gives the work to compress a gas at constant temperature, for one mole.",
        [
            ("p1", P, "The inlet pressure."),
            ("p2", P, "The outlet pressure."),
            ("t", K, "The gas temperature."),
            ("z", N, "The compressibility factor."),
        ],
        "one number: the work in J/mol.",
        [1e5, 1e6, 300, 1],
    ),
    "isentropic_work_compression": (
        "Gives the work to compress a gas with an isentropic efficiency, for one mole.",
        [
            ("t1", K, "The inlet temperature."),
            ("k", N, "The ratio of specific heats."),
            ("p1", P, "The inlet pressure."),
            ("p2", P, "The outlet pressure."),
            ("z", N, "The compressibility factor."),
            ("eta", N, "The isentropic efficiency, above 0 and not above 1."),
        ],
        "one number: the work in J/mol.",
        [300, 1.4, 1e5, 1e6, 1, 0.78],
    ),
    "isentropic_t_rise_compression": (
        "Gives the rise of the gas temperature in a compressor with an isentropic efficiency.",
        [
            ("t1", K, "The inlet temperature."),
            ("p1", P, "The inlet pressure."),
            ("p2", P, "The outlet pressure."),
            ("k", N, "The ratio of specific heats."),
            ("eta", N, "The isentropic efficiency, above 0 and not above 1."),
        ],
        "one number: the temperature rise in kelvin.",
        [286.8, 54050, 432400, 1.4, 0.78],
    ),
    "polytropic_exponent": (
        "Gives the polytropic exponent n of a compression from the polytropic efficiency.",
        [
            ("k", N, "The ratio of specific heats."),
            ("eta_p", N, "The polytropic efficiency."),
        ],
        "one number: the exponent n (no unit).",
        [1.4, 0.78],
    ),
    "polytropic_efficiency_from_exponent": (
        "Gives the polytropic efficiency from the polytropic exponent.",
        [
            ("k", N, "The ratio of specific heats."),
            ("n", N, "The polytropic exponent."),
        ],
        "one number: the polytropic efficiency (no unit).",
        [1.4, 1.578034682080925],
    ),
    "isentropic_efficiency_from_polytropic": (
        "Converts a polytropic efficiency to an isentropic efficiency for a given pressure ratio.",
        [
            ("pressure_ratio", N, "The outlet pressure over the inlet pressure."),
            ("k", N, "The ratio of specific heats."),
            ("eta_p", N, "The polytropic efficiency."),
        ],
        "one number: the isentropic efficiency (no unit).",
        [10, 1.4, 0.78],
    ),
    "polytropic_efficiency_from_isentropic": (
        "Converts an isentropic efficiency to a polytropic efficiency for a given pressure ratio.",
        [
            ("pressure_ratio", N, "The outlet pressure over the inlet pressure."),
            ("k", N, "The ratio of specific heats."),
            ("eta_s", N, "The isentropic efficiency."),
        ],
        "one number: the polytropic efficiency (no unit).",
        [10, 1.4, 0.702761419126386],
    ),
    "compression_power": (
        "Gives the power of a compressor from the work for one mole and the molar flow.",
        [
            ("work_per_mol", "J/mol", "The work for one mole."),
            ("molar_flow", "mol/s", "The molar flow."),
        ],
        "one number: the power in watts.",
        [5000, 3],
    ),
    "compression_power_mass": (
        (
            "Gives the power of a compressor from the work for one mole, "
            "the molar mass and the mass flow."
        ),
        [
            ("work_per_mol", "J/mol", "The work for one mole."),
            ("molar_mass", "kg/mol", "The molar mass of the gas."),
            ("mass_flow", "kg/s", "The mass flow."),
        ],
        "one number: the power in watts.",
        [5000, 0.016, 2],
    ),
    "nozzle_regime": (
        "Tells in which flow state a converging-diverging nozzle works.",
        [
            ("area_ratio", N, "The exit area over the throat area."),
            (
                "back_pressure_ratio",
                N,
                "The back pressure over the stagnation pressure.",
            ),
            ("k", N, "The ratio of specific heats."),
        ],
        "one integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.",
        [2.0, 0.6, 1.4],
    ),
}
INPUT_DOC = (
    "The pipeline input: sg (gas specific gravity), t_avg (K), "
    "length (m), diameter (m), p1 and p2 (Pa), z_avg, "
    "efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). "
    "Each is finite; the lengths, pressures and temperatures are "
    "above 0."
)
FORM_DOC = (
    "The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, "
    "3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT."
)
for n, (words, res, _ex, what) in {
    "pipeline_flow": (
        (
            "Gives the gas flow of a pipeline from the pressures at its "
            "two ends, for one pipeline formula."
        ),
        "one number: the volume flow at the standard state in m^3/s.",
        None,
        "flow",
    ),
    "pipeline_flow_all": (
        "Gives the gas flow of a pipeline for all eight pipeline formulas.",
        "a list of 8 numbers: the flows in the order of the formula codes.",
        None,
        "all",
    ),
    "pipeline_inlet_pressure": (
        (
            "Gives the inlet pressure that a pipeline needs for a given "
            "flow, for one pipeline formula."
        ),
        "one number: the inlet pressure in pascals.",
        None,
        "q",
    ),
    "pipeline_outlet_pressure": (
        "Gives the outlet pressure of a pipeline for a given flow, for one pipeline formula.",
        "one number: the outlet pressure in pascals.",
        None,
        "q",
    ),
    "pipeline_length": (
        "Gives the pipeline length that passes a given flow, for one pipeline formula.",
        "one number: the length in metres.",
        None,
        "q",
    ),
    "pipeline_diameter": (
        "Gives the pipe diameter that passes a given flow, for one pipeline formula.",
        "one number: the diameter in metres.",
        None,
        "q",
    ),
}.items():
    a = []
    if what != "all":
        a.append(("formula", N, FORM_DOC))
    a.append(("input", "record", INPUT_DOC))
    if what == "q":
        a.append(("q", "m^3/s", "The volume flow at the standard state."))
    SPEC[n] = (words, a, res, "PIPE_" + what)
