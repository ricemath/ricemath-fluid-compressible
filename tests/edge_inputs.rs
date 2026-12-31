//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_compressible::pipeline::{PIPELINE_FORMULAS, PipelineInput, PipelineStdDev};
use ricemath_fluid_compressible::*;
use ricemath_fluid_compressible::{
    compression::*, conical::*, nozzle::*, pipe_flow::*, pipeline::*, reflection::*,
    shock_polar::*, vibrational::*,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    let first = call(good);
    assert!(
        first.is_ok(),
        "{name}: the good input fails: {:?}",
        first.err()
    );
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn scalar_functions_0() {
    sweeps! {
        vibrational_gamma(gamma = 1.4, theta_v = 3000.0, temperature = 300.0) => vibrational_gamma(gamma, theta_v, temperature);
        vibrational_isentropic_mach(gamma = 1.4, theta_v = 3000.0, total_temperature = 600.0, temperature = 300.0) => vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature);
        vibrational_isentropic_pressure_ratio(gamma = 1.4, theta_v = 3000.0, total_temperature = 600.0, temperature = 300.0) => vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature);
        vibrational_normal_shock(gamma = 1.4, theta_v = 3000.0, mach = 2.0, temperature = 300.0) => vibrational_normal_shock(gamma, theta_v, mach, temperature);
        conical_shock_flow_taylor_maccoll(gamma = 1.4, mach = 2.0, beta = 0.8) => conical_shock_flow_taylor_maccoll(gamma, mach, beta);
        conical_shock_max_cone_angle_taylor_maccoll(gamma = 1.4, mach = 2.0) => conical_shock_max_cone_angle_taylor_maccoll(gamma, mach);
        conical_shock_wave_angle_taylor_maccoll(gamma = 1.4, mach = 2.0, cone_angle = 0.2) => conical_shock_wave_angle_taylor_maccoll(gamma, mach, cone_angle, ShockBranch::Weak);
        conical_shock_wave_angle_taylor_maccoll(gamma = 1.4, mach = 2.0, cone_angle = 0.2) => conical_shock_wave_angle_taylor_maccoll(gamma, mach, cone_angle, ShockBranch::Strong);
        isentropic_temperature_ratio(gamma = 1.4, mach = 2.0) => isentropic_temperature_ratio(gamma, mach);
        isentropic_pressure_ratio(gamma = 1.4, mach = 2.0) => isentropic_pressure_ratio(gamma, mach);
        isentropic_density_ratio(gamma = 1.4, mach = 2.0) => isentropic_density_ratio(gamma, mach);
        isentropic_area_ratio(gamma = 1.4, mach = 2.0) => isentropic_area_ratio(gamma, mach);
        mass_flow_parameter(mach = 2.0, k = 1.4) => mass_flow_parameter(mach, k);
        choked_flow_parameter(k = 1.4) => choked_flow_parameter(k);
        mass_flow(area = 1.0, mach = 2.0, p0 = 100_000.0, t0 = 300.0, k = 1.4, r = 287.0) => mass_flow(area, mach, p0, t0, k, r);
        choked_mass_flow(throat_area = 1.0, p0 = 100_000.0, t0 = 300.0, k = 1.4, r = 287.0) => choked_mass_flow(throat_area, p0, t0, k, r);
        throat_area_for_mass_flow(mdot = 100.0, p0 = 100_000.0, t0 = 300.0, k = 1.4, r = 287.0) => throat_area_for_mass_flow(mdot, p0, t0, k, r);
        critical_pressure_ratio(k = 1.4) => critical_pressure_ratio(k);
        discharge_mass_flow(area = 1.0, p0 = 100_000.0, t0 = 300.0, back_pressure = 50_000.0, k = 1.4, r = 287.0, discharge_coefficient = 0.9) => discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient);
        nozzle_pressure_ratios(area_ratio = 2.0, k = 1.4) => nozzle_pressure_ratios(area_ratio, k);
        nozzle_regime(area_ratio = 2.0, back_pressure_ratio = 0.5, k = 1.4) => nozzle_regime(area_ratio, back_pressure_ratio, k);
        nozzle_shock_location(area_ratio = 2.0, back_pressure_ratio = 0.85, k = 1.4) => nozzle_shock_location(area_ratio, back_pressure_ratio, k);
        thrust_coefficient(area_ratio = 2.0, ambient_pressure_ratio = 0.01, k = 1.4) => thrust_coefficient(area_ratio, ambient_pressure_ratio, k);
        thrust(throat_area = 1.0, p0 = 100_000.0, coefficient = 1.5) => thrust(throat_area, p0, coefficient);
        characteristic_velocity(t0 = 300.0, k = 1.4, r = 287.0) => characteristic_velocity(t0, k, r);
    }
}

#[test]
fn scalar_functions_1() {
    sweeps! {
        specific_impulse(thrust_coefficient = 1.5, characteristic_velocity = 1000.0) => specific_impulse(thrust_coefficient, characteristic_velocity);
        oblique_shock_wave_angle(gamma = 1.4, mach = 2.0, theta = 0.2) => oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Weak);
        oblique_shock_wave_angle(gamma = 1.4, mach = 2.0, theta = 0.2) => oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Strong);
        oblique_shock_deflection(gamma = 1.4, mach = 2.0, beta = 0.8) => oblique_shock_deflection(gamma, mach, beta);
        oblique_shock_downstream_mach(gamma = 1.4, mach = 2.0, beta = 0.8) => oblique_shock_downstream_mach(gamma, mach, beta);
        oblique_shock_max_deflection(gamma = 1.4, mach = 2.0) => oblique_shock_max_deflection(gamma, mach);
        oblique_shock_max_deflection_wave_angle(gamma = 1.4, mach = 2.0) => oblique_shock_max_deflection_wave_angle(gamma, mach);
        oblique_shock_sonic_wave_angle(gamma = 1.4, mach = 2.0) => oblique_shock_sonic_wave_angle(gamma, mach);
        oblique_shock_sonic_deflection(gamma = 1.4, mach = 2.0) => oblique_shock_sonic_deflection(gamma, mach);
        rayleigh_pressure_ratio(gamma = 1.4, mach = 2.0) => rayleigh_pressure_ratio(gamma, mach);
        rayleigh_temperature_ratio(gamma = 1.4, mach = 2.0) => rayleigh_temperature_ratio(gamma, mach);
        rayleigh_density_ratio(gamma = 1.4, mach = 2.0) => rayleigh_density_ratio(gamma, mach);
        rayleigh_velocity_ratio(gamma = 1.4, mach = 2.0) => rayleigh_velocity_ratio(gamma, mach);
        rayleigh_total_temperature_ratio(gamma = 1.4, mach = 2.0) => rayleigh_total_temperature_ratio(gamma, mach);
        rayleigh_total_pressure_ratio(gamma = 1.4, mach = 2.0) => rayleigh_total_pressure_ratio(gamma, mach);
        rayleigh_mach_from_total_temperature_ratio(gamma = 1.4, ratio = 0.8) => rayleigh_mach_from_total_temperature_ratio(gamma, ratio, Regime::Subsonic);
        rayleigh_mach_from_total_temperature_ratio(gamma = 1.4, ratio = 0.8) => rayleigh_mach_from_total_temperature_ratio(gamma, ratio, Regime::Supersonic);
        rayleigh_mach_from_total_pressure_ratio(gamma = 1.4, ratio = 1.1) => rayleigh_mach_from_total_pressure_ratio(gamma, ratio, Regime::Subsonic);
        rayleigh_mach_from_total_pressure_ratio(gamma = 1.4, ratio = 1.1) => rayleigh_mach_from_total_pressure_ratio(gamma, ratio, Regime::Supersonic);
        rayleigh_mach_from_pressure_ratio(gamma = 1.4, ratio = 1.1) => rayleigh_mach_from_pressure_ratio(gamma, ratio);
        isothermal_work_compression(p1 = 100_000.0, p2 = 300_000.0, t = 300.0, z = 1.0) => isothermal_work_compression(p1, p2, t, z);
        isentropic_work_compression(t1 = 300.0, k = 1.4, p1 = 100_000.0, p2 = 300_000.0, z = 1.0, eta = 0.75) => isentropic_work_compression(t1, k, p1, p2, z, eta);
        isentropic_t_rise_compression(t1 = 300.0, p1 = 100_000.0, p2 = 300_000.0, k = 1.4, eta = 0.75) => isentropic_t_rise_compression(t1, p1, p2, k, eta);
        polytropic_exponent(k = 1.4, eta_p = 0.75) => polytropic_exponent(k, eta_p);
        polytropic_efficiency_from_exponent(k = 1.4, n = 1.5) => polytropic_efficiency_from_exponent(k, n);
    }
}

#[test]
fn scalar_functions_2() {
    sweeps! {
        isentropic_efficiency_from_polytropic(pressure_ratio = 3.0, k = 1.4, eta_p = 0.75) => isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p);
        polytropic_efficiency_from_isentropic(pressure_ratio = 3.0, k = 1.4, eta_s = 0.75) => polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s);
        compression_power(work_per_mol = 5000.0, molar_flow = 1.0) => compression_power(work_per_mol, molar_flow);
        compression_power_mass(work_per_mol = 5000.0, molar_mass = 0.029, mass_flow = 1.0) => compression_power_mass(work_per_mol, molar_mass, mass_flow);
        prandtl_meyer_angle(gamma = 1.4, mach = 2.0) => prandtl_meyer_angle(gamma, mach);
        prandtl_meyer_max_angle(gamma = 1.4) => prandtl_meyer_max_angle(gamma);
        prandtl_meyer_mach(gamma = 1.4, nu = 0.5) => prandtl_meyer_mach(gamma, nu);
        expansion_fan_mach(gamma = 1.4, mach = 2.0, turn = 0.1) => expansion_fan_mach(gamma, mach, turn);
        mach_angle(mach = 2.0) => mach_angle(mach);
        normal_shock_mach_from_pressure_ratio(gamma = 1.4, ratio = 1.1) => normal_shock_mach_from_pressure_ratio(gamma, ratio);
        normal_shock_mach_from_density_ratio(gamma = 1.4, ratio = 1.1) => normal_shock_mach_from_density_ratio(gamma, ratio);
        normal_shock_mach_from_temperature_ratio(gamma = 1.4, ratio = 1.1) => normal_shock_mach_from_temperature_ratio(gamma, ratio);
        normal_shock_mach_from_downstream_mach(gamma = 1.4, mach2 = 0.7) => normal_shock_mach_from_downstream_mach(gamma, mach2);
        normal_shock_mach_from_total_pressure_ratio(gamma = 1.4, ratio = 0.8) => normal_shock_mach_from_total_pressure_ratio(gamma, ratio);
        isentropic_mach_from_temperature_ratio(gamma = 1.4, ratio = 1.1) => isentropic_mach_from_temperature_ratio(gamma, ratio);
        isentropic_mach_from_pressure_ratio(gamma = 1.4, ratio = 1.1) => isentropic_mach_from_pressure_ratio(gamma, ratio);
        isentropic_mach_from_density_ratio(gamma = 1.4, ratio = 1.1) => isentropic_mach_from_density_ratio(gamma, ratio);
        isentropic_mach_from_area_ratio(gamma = 1.4, ratio = 1.2) => isentropic_mach_from_area_ratio(gamma, ratio, Regime::Subsonic);
        isentropic_mach_from_area_ratio(gamma = 1.4, ratio = 1.2) => isentropic_mach_from_area_ratio(gamma, ratio, Regime::Supersonic);
        fanno_temperature_ratio(gamma = 1.4, mach = 2.0) => fanno_temperature_ratio(gamma, mach);
        fanno_pressure_ratio(gamma = 1.4, mach = 2.0) => fanno_pressure_ratio(gamma, mach);
        fanno_density_ratio(gamma = 1.4, mach = 2.0) => fanno_density_ratio(gamma, mach);
        fanno_velocity_ratio(gamma = 1.4, mach = 2.0) => fanno_velocity_ratio(gamma, mach);
        fanno_total_pressure_ratio(gamma = 1.4, mach = 2.0) => fanno_total_pressure_ratio(gamma, mach);
        fanno_friction_parameter(gamma = 1.4, mach = 2.0) => fanno_friction_parameter(gamma, mach);
    }
}

#[test]
fn scalar_functions_3() {
    sweeps! {
        oblique_shock_regular_reflection(gamma = 1.4, mach = 3.0, incident_beta = 0.55) => oblique_shock_regular_reflection(gamma, mach, incident_beta, ShockBranch::Weak);
        oblique_shock_regular_reflection(gamma = 1.4, mach = 3.0, incident_beta = 0.55) => oblique_shock_regular_reflection(gamma, mach, incident_beta, ShockBranch::Strong);
        end_wall_reflected_shock_pressure_ratio(gamma = 1.4, incident_mach = 2.0) => end_wall_reflected_shock_pressure_ratio(gamma, incident_mach);
        shock_polar_velocity(gamma = 1.4, mach = 2.0, beta = 0.8) => shock_polar_velocity(gamma, mach, beta);
        shock_polar_pressure(gamma = 1.4, mach = 2.0, beta = 0.8) => shock_polar_pressure(gamma, mach, beta);
        fanno_mach_from_friction_parameter(gamma = 1.4, value = 0.05) => fanno_mach_from_friction_parameter(gamma, value, Regime::Subsonic);
        fanno_mach_from_friction_parameter(gamma = 1.4, value = 0.05) => fanno_mach_from_friction_parameter(gamma, value, Regime::Supersonic);
        fanno_mach_from_total_pressure_ratio(gamma = 1.4, ratio = 1.1) => fanno_mach_from_total_pressure_ratio(gamma, ratio, Regime::Subsonic);
        fanno_mach_from_total_pressure_ratio(gamma = 1.4, ratio = 1.1) => fanno_mach_from_total_pressure_ratio(gamma, ratio, Regime::Supersonic);
        fanno_mach_from_temperature_ratio(gamma = 1.4, ratio = 0.8) => fanno_mach_from_temperature_ratio(gamma, ratio);
        fanno_mach_from_pressure_ratio(gamma = 1.4, ratio = 1.1) => fanno_mach_from_pressure_ratio(gamma, ratio);
        normal_shock_mach(gamma = 1.4, mach = 2.0) => normal_shock_mach(gamma, mach);
        normal_shock_pressure_ratio(gamma = 1.4, mach = 2.0) => normal_shock_pressure_ratio(gamma, mach);
        normal_shock_density_ratio(gamma = 1.4, mach = 2.0) => normal_shock_density_ratio(gamma, mach);
        normal_shock_temperature_ratio(gamma = 1.4, mach = 2.0) => normal_shock_temperature_ratio(gamma, mach);
        normal_shock_total_pressure_ratio(gamma = 1.4, mach = 2.0) => normal_shock_total_pressure_ratio(gamma, mach);
        normal_shock_pitot_ratio(gamma = 1.4, mach = 2.0) => normal_shock_pitot_ratio(gamma, mach);
        isothermal_choke_pressure_ratio(loss = 1.0) => isothermal_choke_pressure_ratio(loss);
        isothermal_mass_flux(p1 = 500_000.0, p2 = 400_000.0, temperature = 300.0, gas_constant = 287.0, friction_factor = 0.02, length = 100.0, diameter = 0.1) => isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter);
        isothermal_outlet_pressure(p1 = 500_000.0, mass_flux = 10.0, temperature = 300.0, gas_constant = 287.0, friction_factor = 0.02, length = 100.0, diameter = 0.1) => isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter);
        isothermal_inlet_pressure(p2 = 400_000.0, mass_flux = 10.0, temperature = 300.0, gas_constant = 287.0, friction_factor = 0.02, length = 100.0, diameter = 0.1) => isothermal_inlet_pressure(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter);
        adiabatic_mass_flux(gamma = 1.4, p1 = 500_000.0, t1 = 300.0, p2 = 400_000.0, gas_constant = 287.0, loss = 1.0) => adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss);
        volumetric_flow_at_reference(mass_flow = 1.0, gas_constant = 287.0, reference_pressure = 101_325.0, reference_temperature = 288.15) => volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature);
    }
}

/// The pipeline input from six numbers.
fn input(a: [f64; 6]) -> PipelineInput<f64> {
    PipelineInput::new(a[0], a[1], a[2], a[3], a[4], a[5])
}

/// The pipeline input from the five other fields.
fn input_rest(a: [f64; 5]) -> PipelineInput<f64> {
    let mut x = PipelineInput::new(0.6, 288.0, 1.0e5, 0.5, 5.0e6, 4.0e6);
    (x.z_avg, x.efficiency, x.viscosity, x.t_std, x.p_std) = (a[0], a[1], a[2], a[3], a[4]);
    x
}

#[test]
fn pipeline_functions() {
    let good = input([0.6, 288.0, 1.0e5, 0.5, 5.0e6, 4.0e6]);
    for f in PIPELINE_FORMULAS {
        let q = pipeline_flow(f, &good).unwrap();
        sweeps! {
            pipeline_flow(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6) => pipeline_flow(f, &input([a, b, c, d, e, g]));
            pipeline_flow(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0) => pipeline_flow(f, &input_rest([a, b, c, d, e]));
            pipeline_flow_all(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0) => {
                let mut out = [0.0; 8];
                pipeline_flow_all(&input_rest([a, b, c, d, e]), &mut out).map(|()| out)
            };
            pipeline_inlet_pressure(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0, h = q) => pipeline_inlet_pressure(f, &input_rest([a, b, c, d, e]), h);
            pipeline_outlet_pressure(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0, h = q) => pipeline_outlet_pressure(f, &input_rest([a, b, c, d, e]), h);
            pipeline_length(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0, h = q) => pipeline_length(f, &input_rest([a, b, c, d, e]), h);
            pipeline_diameter(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0, h = q) => pipeline_diameter(f, &input_rest([a, b, c, d, e]), h);
            pipeline_flow_budget(a = 1.0, b = 1.0, c = 1.0e-5, d = 288.7, e = 101_325.0) => pipeline_flow_budget(f, &input_rest([a, b, c, d, e]), &PipelineStdDev::exact());
            pipeline_flow_all(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6) => {
                let mut out = [0.0; 8];
                pipeline_flow_all(&input([a, b, c, d, e, g]), &mut out).map(|()| out)
            };
            pipeline_inlet_pressure(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6, h = q) => pipeline_inlet_pressure(f, &input([a, b, c, d, e, g]), h);
            pipeline_outlet_pressure(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6, h = q) => pipeline_outlet_pressure(f, &input([a, b, c, d, e, g]), h);
            pipeline_length(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6, h = q) => pipeline_length(f, &input([a, b, c, d, e, g]), h);
            pipeline_diameter(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6, h = q) => pipeline_diameter(f, &input([a, b, c, d, e, g]), h);
            pipeline_flow_budget(a = 0.6, b = 288.0, c = 1.0e5, d = 0.5, e = 5.0e6, g = 4.0e6) => pipeline_flow_budget(f, &input([a, b, c, d, e, g]), &PipelineStdDev::exact());
        }
    }
}

#[test]
fn batch_functions() {
    sweeps! {
        isentropic_temperature_ratio_batch(a = 1.4, b = 2.0) => {
            let mut out = [Ok(0.0)];
            isentropic_temperature_ratio_batch(&[a], &[b], &mut out).map_err(|e| e.to_string()).and_then(|()| out[0].map_err(|e| e.to_string()))
        };
        normal_shock_pressure_ratio_batch(a = 1.4, b = 2.0) => {
            let mut out = [Ok(0.0)];
            normal_shock_pressure_ratio_batch(&[a], &[b], &mut out).map_err(|e| e.to_string()).and_then(|()| out[0].map_err(|e| e.to_string()))
        };
    }
}

#[test]
fn constructors_and_kernel_name() {
    // `new` and `exact` take numbers that are checked later, not at the call.
    let x = PipelineInput::<f64>::new(0.6, 288.0, 1.0e5, 0.5, 5.0e6, 4.0e6);
    assert_eq!(x.sg.to_bits(), 0.6f64.to_bits());
    let e = PipelineStdDev::<f64>::exact();
    assert_eq!(e.sg.to_bits(), 0.0f64.to_bits());
    assert_ne!(batch_kernel(), "");
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let mut empty: [Result<f64, Error>; 0] = [];
    assert!(isentropic_temperature_ratio_batch::<f64>(&[], &[], &mut empty).is_ok());
    assert!(normal_shock_pressure_ratio_batch::<f64>(&[], &[], &mut empty).is_ok());
    let mut one = [Ok(0.0)];
    let mut two = [Ok(0.0), Ok(0.0)];
    for (g, m) in [
        (&[][..], &[1.0][..]),
        (&[1.4][..], &[][..]),
        (&[1.4, 1.4][..], &[2.0][..]),
    ] {
        assert!(isentropic_temperature_ratio_batch::<f64>(g, m, &mut one).is_err());
        assert!(normal_shock_pressure_ratio_batch::<f64>(g, m, &mut one).is_err());
    }
    assert!(isentropic_temperature_ratio_batch::<f64>(&[1.4], &[2.0], &mut two).is_err());
    assert!(normal_shock_pressure_ratio_batch::<f64>(&[1.4], &[2.0], &mut empty).is_err());
}

// Names of the C header that are not plain Rust functions of their own. The sweeps above call the
// Rust function that the C name wraps:
// error_kind, error_kind_name, status_name, version: C-only helpers, no number goes in.
// nozzle_mass_flow, nozzle_choked_mass_flow, nozzle_choked_flow_parameter, nozzle_mass_flow_parameter,
// nozzle_critical_pressure_ratio, nozzle_discharge_mass_flow, nozzle_throat_area_for_mass_flow,
// nozzle_thrust, nozzle_thrust_coefficient, nozzle_characteristic_velocity, nozzle_specific_impulse:
// the C names of the nozzle functions with the same ending.
