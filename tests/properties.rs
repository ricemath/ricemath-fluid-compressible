//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//!
//! Tolerances: a forward function is exact to a few units of the last place (1e-12 relative for a
//! chain of three calls). A root solve ends when the bracket is 2 EPSILON wide, so an inverse is
//! as good as the condition of the problem; the ranges below keep the problem well conditioned and
//! the round trips use 1e-9.

use ricemath_fluid_compressible::pipeline::{PIPELINE_FORMULAS, PipelineInput};
use ricemath_fluid_compressible::{
    Regime, ShockBranch, batch::*, expansion_fan_mach, fanno_density_ratio,
    fanno_mach_from_pressure_ratio, fanno_pressure_ratio, fanno_temperature_ratio,
    fanno_velocity_ratio, isentropic_area_ratio, isentropic_density_ratio,
    isentropic_mach_from_area_ratio, isentropic_mach_from_temperature_ratio,
    isentropic_pressure_ratio, isentropic_temperature_ratio, mach_angle,
    normal_shock_density_ratio, normal_shock_mach, normal_shock_mach_from_downstream_mach,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, oblique_shock_deflection,
    oblique_shock_downstream_mach, oblique_shock_max_deflection, oblique_shock_wave_angle,
    prandtl_meyer_angle, prandtl_meyer_mach, rayleigh_density_ratio,
    rayleigh_mach_from_pressure_ratio, rayleigh_pressure_ratio, rayleigh_temperature_ratio,
    rayleigh_velocity_ratio,
};
use ricemath_fluid_compressible::{
    compression::*, conical::*, nozzle::*, pipe_flow::*, pipeline::*, reflection::*, vibrational::*,
};

const CASES: u32 = 2000;
/// The tolerance of a round trip through a root solve.
const ROUND_TRIP: f64 = 1e-9;
/// The tolerance of an identity between forward functions.
const IDENTITY: f64 = 1e-12;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    law_cases(CASES, seed, limits, check);
}

/// Runs a law with a given number of cases (for a law that solves eight formulas in each case).
fn law_cases<const N: usize>(
    cases: u32,
    seed: u64,
    limits: [(f64, f64); N],
    check: impl Fn([f64; N]),
) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn isentropic_temperature_ratio_and_mach_are_inverse_functions() {
    law(1, [(1.1, 1.67), (0.5, 4.0)], |[g, m]| {
        let r = isentropic_temperature_ratio(g, m).unwrap();
        close(
            "mach",
            isentropic_mach_from_temperature_ratio(g, r).unwrap(),
            m,
            ROUND_TRIP,
        );
    });
}

#[test]
fn isentropic_ratios_obey_the_ideal_gas_law() {
    law(2, [(1.1, 1.67), (0.0, 5.0)], |[g, m]| {
        let t = isentropic_temperature_ratio(g, m).unwrap();
        let p = isentropic_pressure_ratio(g, m).unwrap();
        let d = isentropic_density_ratio(g, m).unwrap();
        close("p = rho T", d * t, p, IDENTITY);
        close("p = T^(g/(g-1))", t.powf(g / (g - 1.0)), p, 1e-11);
    });
}

#[test]
fn isentropic_area_ratio_and_mach_are_inverse_functions_in_both_regimes() {
    law(3, [(1.1, 1.67), (1.5, 4.0)], |[g, m]| {
        let a = isentropic_area_ratio(g, m).unwrap();
        let sup = isentropic_mach_from_area_ratio(g, a, Regime::Supersonic).unwrap();
        close("supersonic", sup, m, ROUND_TRIP);
        let sub = isentropic_mach_from_area_ratio(g, a, Regime::Subsonic).unwrap();
        assert!(
            sub < 1.0 && sup > 1.0,
            "the regimes are not ordered: {sub} {sup}"
        );
        close(
            "same area",
            isentropic_area_ratio(g, sub).unwrap(),
            a,
            ROUND_TRIP,
        );
    });
}

#[test]
fn normal_shock_downstream_mach_is_subsonic_and_inverts() {
    law(4, [(1.1, 1.67), (1.2, 6.0)], |[g, m]| {
        let m2 = normal_shock_mach(g, m).unwrap();
        assert!(m2 < 1.0, "downstream Mach {m2} at {m}");
        close(
            "upstream",
            normal_shock_mach_from_downstream_mach(g, m2).unwrap(),
            m,
            1e-8,
        );
    });
}

#[test]
fn normal_shock_ratios_obey_the_ideal_gas_law() {
    law(5, [(1.1, 1.67), (1.01, 8.0)], |[g, m]| {
        let p = normal_shock_pressure_ratio(g, m).unwrap();
        let d = normal_shock_density_ratio(g, m).unwrap();
        let t = normal_shock_temperature_ratio(g, m).unwrap();
        close("p = rho T", d * t, p, IDENTITY);
        assert!(
            p > 1.0 && d > 1.0 && t > 1.0,
            "a shock compresses: {p} {d} {t}"
        );
    });
}

#[test]
fn fanno_ratios_conserve_mass_and_obey_the_ideal_gas_law() {
    law(6, [(1.1, 1.67), (0.2, 4.0)], |[g, m]| {
        let t = fanno_temperature_ratio(g, m).unwrap();
        let p = fanno_pressure_ratio(g, m).unwrap();
        let d = fanno_density_ratio(g, m).unwrap();
        let v = fanno_velocity_ratio(g, m).unwrap();
        close("p = rho T", d * t, p, IDENTITY);
        close("mass", d * v, 1.0, IDENTITY);
        close(
            "mach",
            fanno_mach_from_pressure_ratio(g, p).unwrap(),
            m,
            ROUND_TRIP,
        );
    });
}

#[test]
fn rayleigh_ratios_conserve_mass_and_obey_the_ideal_gas_law() {
    law(7, [(1.1, 1.67), (0.2, 4.0)], |[g, m]| {
        let t = rayleigh_temperature_ratio(g, m).unwrap();
        let p = rayleigh_pressure_ratio(g, m).unwrap();
        let d = rayleigh_density_ratio(g, m).unwrap();
        let v = rayleigh_velocity_ratio(g, m).unwrap();
        close("p = rho T", d * t, p, IDENTITY);
        close("mass", d * v, 1.0, IDENTITY);
        close(
            "mach",
            rayleigh_mach_from_pressure_ratio(g, p).unwrap(),
            m,
            ROUND_TRIP,
        );
    });
}

#[test]
fn prandtl_meyer_angle_and_mach_are_inverse_functions_and_add_turns() {
    law(8, [(1.1, 1.67), (1.1, 5.0), (0.0, 0.2)], |[g, m, turn]| {
        let nu = prandtl_meyer_angle(g, m).unwrap();
        close("mach", prandtl_meyer_mach(g, nu).unwrap(), m, ROUND_TRIP);
        let m2 = expansion_fan_mach(g, m, turn).unwrap();
        close("turn", prandtl_meyer_angle(g, m2).unwrap() - nu, turn, 1e-6);
        assert!(m2 >= m, "an expansion speeds the flow up: {m} {m2}");
    });
}

#[test]
fn mach_angle_is_the_arc_sine_of_the_inverse_mach() {
    law(9, [(1.0001, 20.0)], |[m]| {
        close("sin", libm::sin(mach_angle(m).unwrap()), 1.0 / m, 1e-11);
    });
}

#[test]
fn oblique_wave_angle_and_deflection_are_inverse_functions() {
    law(
        10,
        [(1.1, 1.67), (1.5, 6.0), (0.05, 0.9)],
        |[g, m, share]| {
            let theta = share * oblique_shock_max_deflection(g, m).unwrap();
            let beta = oblique_shock_wave_angle(g, m, theta, ShockBranch::Weak).unwrap();
            close(
                "deflection",
                oblique_shock_deflection(g, m, beta).unwrap(),
                theta,
                1e-8,
            );
            let strong = oblique_shock_wave_angle(g, m, theta, ShockBranch::Strong).unwrap();
            assert!(
                strong >= beta,
                "the strong wave is steeper: {beta} {strong}"
            );
        },
    );
}

#[test]
fn oblique_shock_normal_component_follows_the_normal_shock() {
    law(
        11,
        [(1.1, 1.67), (1.5, 6.0), (0.05, 0.9)],
        |[g, m, share]| {
            let theta = share * oblique_shock_max_deflection(g, m).unwrap();
            let beta = oblique_shock_wave_angle(g, m, theta, ShockBranch::Weak).unwrap();
            let m2 = oblique_shock_downstream_mach(g, m, beta).unwrap();
            let mn2 = normal_shock_mach(g, m * libm::sin(beta)).unwrap();
            close("normal Mach", m2 * libm::sin(beta - theta), mn2, 1e-8);
        },
    );
}

#[test]
fn conical_shock_cone_angle_is_below_the_wave_angle_and_the_wave_angle_is_recovered() {
    // Each case solves the cone flow three times, so this law has fewer cases.
    law_cases(
        120,
        12,
        [(1.2, 1.67), (2.0, 6.0), (0.05, 0.95)],
        |[g, m, u]| {
            let mu = libm::asin(1.0 / m);
            let beta = mu + u * (core::f64::consts::FRAC_PI_2 - mu);
            let flow = conical_shock_flow_taylor_maccoll(g, m, beta).unwrap();
            assert!(flow.cone_angle < beta, "{} {beta}", flow.cone_angle);
            let weak =
                conical_shock_wave_angle_taylor_maccoll(g, m, flow.cone_angle, ShockBranch::Weak)
                    .unwrap();
            let strong =
                conical_shock_wave_angle_taylor_maccoll(g, m, flow.cone_angle, ShockBranch::Strong)
                    .unwrap();
            let near = |x: f64| (x - beta).abs() <= 1e-6 * beta;
            assert!(near(weak) || near(strong), "{beta}: {weak} {strong}");
        },
    );
}

#[test]
fn conical_shock_cone_angle_is_below_the_wave_angle() {
    law(12, [(1.2, 1.67), (2.0, 6.0), (0.05, 0.95)], |[g, m, u]| {
        let mu = libm::asin(1.0 / m);
        let beta = mu + u * (core::f64::consts::FRAC_PI_2 - mu);
        let flow = conical_shock_flow_taylor_maccoll(g, m, beta).unwrap();
        assert!(flow.cone_angle < beta, "{} {beta}", flow.cone_angle);
        assert!(flow.cone_angle > 0.0 && flow.surface_mach > 0.0, "{flow:?}");
    });
}

#[test]
fn choked_flow_scales_with_area_pressure_and_inverse_square_root_of_temperature() {
    law(
        13,
        [(0.5, 2.0), (1.0e5, 1.0e7), (250.0, 900.0), (1.1, 1.67)],
        |[a, p, t, k]| {
            let base = choked_mass_flow(a, p, t, k, 287.0).unwrap();
            close(
                "area",
                choked_mass_flow(2.0 * a, p, t, k, 287.0).unwrap(),
                2.0 * base,
                IDENTITY,
            );
            close(
                "pressure",
                choked_mass_flow(a, 3.0 * p, t, k, 287.0).unwrap(),
                3.0 * base,
                IDENTITY,
            );
            close(
                "temperature",
                choked_mass_flow(a, p, 4.0 * t, k, 287.0).unwrap(),
                0.5 * base,
                1e-11,
            );
            close(
                "mach one",
                mass_flow(a, 1.0, p, t, k, 287.0).unwrap(),
                base,
                1e-11,
            );
            close(
                "throat",
                throat_area_for_mass_flow(base, p, t, k, 287.0).unwrap(),
                a,
                1e-11,
            );
        },
    );
}

#[test]
fn thrust_is_linear_in_area_and_pressure() {
    law(14, [(0.5, 2.0), (1.0e5, 1.0e7), (0.5, 2.0)], |[a, p, c]| {
        let base = thrust(a, p, c).unwrap();
        close("area", thrust(2.0 * a, p, c).unwrap(), 2.0 * base, IDENTITY);
        close(
            "coefficient",
            thrust(a, p, 2.0 * c).unwrap(),
            2.0 * base,
            IDENTITY,
        );
    });
}

#[test]
fn polytropic_exponent_and_efficiency_are_inverse_functions() {
    law(
        15,
        [(1.1, 1.67), (0.5, 0.95), (1.5, 20.0)],
        |[k, eta, ratio]| {
            let n = polytropic_exponent(k, eta).unwrap();
            close(
                "eta_p",
                polytropic_efficiency_from_exponent(k, n).unwrap(),
                eta,
                1e-11,
            );
            let s = isentropic_efficiency_from_polytropic(ratio, k, eta).unwrap();
            close(
                "eta_p again",
                polytropic_efficiency_from_isentropic(ratio, k, s).unwrap(),
                eta,
                1e-9,
            );
        },
    );
}

#[test]
fn isothermal_work_changes_sign_when_the_pressures_swap_and_power_is_linear() {
    law(
        16,
        [(1.0e5, 1.0e6), (1.1, 10.0), (250.0, 500.0), (0.5, 1.0)],
        |[p1, ratio, t, z]| {
            let p2 = p1 * ratio;
            let up = isothermal_work_compression(p1, p2, t, z).unwrap();
            let down = isothermal_work_compression(p2, p1, t, z).unwrap();
            assert!((up + down).abs() <= 1e-11 * up.abs(), "{up} {down}");
            close(
                "power",
                compression_power(up, 3.0).unwrap(),
                3.0 * up,
                IDENTITY,
            );
        },
    );
}

#[test]
fn isothermal_outlet_pressure_returns_the_pressure_of_the_flow() {
    law(
        17,
        [(4.0e5, 6.0e5), (0.05, 0.3), (50.0, 500.0), (0.05, 0.4)],
        |[p1, f, l, d]| {
            let flow = isothermal_mass_flux(p1, 0.9 * p1, 300.0, 287.0, f, l, d).unwrap();
            if flow.choked {
                return;
            }
            let p2 = isothermal_outlet_pressure(p1, flow.mass_flux, 300.0, 287.0, f, l, d).unwrap();
            close("outlet", p2, 0.9 * p1, 1e-9);
            let p1b =
                isothermal_inlet_pressure(0.9 * p1, flow.mass_flux, 300.0, 287.0, f, l, d).unwrap();
            close("inlet", p1b, p1, 1e-9);
        },
    );
}

#[test]
fn adiabatic_flow_slows_down_in_the_pipe_that_loses_pressure() {
    law(
        18,
        [(1.2, 1.5), (3.0e5, 1.0e6), (0.5, 0.95)],
        |[g, p1, share]| {
            if let Ok(flow) = adiabatic_mass_flux(g, p1, 300.0, share * p1, 287.0, 1.0) {
                assert!(flow.mass_flux > 0.0, "{flow:?}");
                assert!(flow.mach2 >= flow.mach1, "{flow:?}");
            }
        },
    );
}

#[test]
fn pipeline_flow_is_linear_in_efficiency_and_inverts_in_pressure_length_and_diameter() {
    let limits = [
        (0.55, 0.9),
        (270.0, 320.0),
        (5.0e4, 3.0e5),
        (0.3, 0.9),
        (3.0e6, 8.0e6),
        (0.5, 0.9),
    ];
    law(19, limits, |[sg, t, l, d, p1, share]| {
        let input = PipelineInput::new(sg, t, l, d, p1, share * p1);
        for f in PIPELINE_FORMULAS {
            let q = pipeline_flow(f, &input).unwrap();
            let mut double = input;
            double.efficiency = 2.0;
            close(
                "efficiency",
                pipeline_flow(f, &double).unwrap(),
                2.0 * q,
                1e-11,
            );
            close(
                "outlet",
                pipeline_outlet_pressure(f, &input, q).unwrap(),
                share * p1,
                1e-9,
            );
            close("length", pipeline_length(f, &input, q).unwrap(), l, 1e-6);
            close(
                "diameter",
                pipeline_diameter(f, &input, q).unwrap(),
                d,
                1e-6,
            );
        }
    });
}

#[test]
fn vibrational_gamma_is_between_one_and_the_frozen_value() {
    law(
        20,
        [(1.2, 1.67), (500.0, 5000.0), (200.0, 2000.0)],
        |[g, theta, t]| {
            let effective = vibrational_gamma(g, theta, t).unwrap();
            assert!(
                effective > 1.0 && effective <= g * (1.0 + 1e-12),
                "{effective} for {g}"
            );
        },
    );
}

#[test]
fn regular_reflection_raises_the_pressure_and_slows_the_flow() {
    law(
        21,
        [(1.2, 1.67), (2.5, 6.0), (0.3, 0.8)],
        |[g, m, share]| {
            let low = libm::asin(1.0 / m);
            let beta = low + share * (0.5 - low).max(0.0);
            if let Ok(r) = oblique_shock_regular_reflection(g, m, beta, ShockBranch::Weak) {
                assert!(r.pressure_ratio > 1.0 && r.downstream_mach < m, "{r:?}");
            }
        },
    );
}

#[test]
fn batch_results_equal_the_scalar_results_bit_for_bit() {
    law(22, [(1.1, 1.67), (0.0, 6.0)], |[g, m]| {
        let mut out = [Ok(0.0)];
        isentropic_temperature_ratio_batch(&[g], &[m], &mut out).unwrap();
        let scalar = isentropic_temperature_ratio(g, m).unwrap();
        assert_eq!(out[0].unwrap().to_bits(), scalar.to_bits());
    });
}

#[test]
fn shock_polar_velocity_and_pressure_have_the_same_deflection() {
    use ricemath_fluid_compressible::shock_polar::{shock_polar_pressure, shock_polar_velocity};

    // Both polars describe the same flow direction; C9 bounds the forward relations.
    law(
        23,
        [(1.1, 1.67), (1.5, 6.0), (0.1, 0.9)],
        |[g, m, share]| {
            let mu = libm::asin(1.0 / m);
            let beta = mu + share * (core::f64::consts::FRAC_PI_2 - mu);
            let (u, v) = shock_polar_velocity(g, m, beta).unwrap();
            let (theta, pressure) = shock_polar_pressure(g, m, beta).unwrap();
            close("polar deflection", libm::atan2(v, u), theta, IDENTITY);
            assert!(
                pressure > 1.0,
                "polar pressure at {g} {m} {beta}: {pressure}"
            );
        },
    );
}
