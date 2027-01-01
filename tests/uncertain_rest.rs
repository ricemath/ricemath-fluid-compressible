// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo checks for the measured forms.
use ricemath_fluid_compressible::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

#[test]
fn isentropic_t_rise_compression_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isentropic_t_rise_compression_u(
        m(300.0, 0.3),
        m(100_000.0, 100.0),
        m(500_000.0, 500.0),
        m(1.4, 0.0014),
        m(0.8, 0.0008),
    )
    .unwrap();
    let f = |[t1, p1, p2, k, eta]: &[f64; 5]| {
        let r = ricemath_fluid_compressible::compression::isentropic_t_rise_compression(
            *t1, *p1, *p2, *k, *eta,
        )
        .unwrap();
        [r]
    };
    check(
        "isentropic_t_rise_compression",
        [300.0, 100_000.0, 500_000.0, 1.4, 0.8],
        [0.3, 100.0, 500.0, 0.0014, 0.0008],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn polytropic_exponent_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::polytropic_exponent_u(
        m(1.4, 0.0014),
        m(0.8, 0.0008),
    )
    .unwrap();
    let f = |[k, eta_p]: &[f64; 2]| {
        let r = ricemath_fluid_compressible::compression::polytropic_exponent(*k, *eta_p).unwrap();
        [r]
    };
    check(
        "polytropic_exponent",
        [1.4, 0.8],
        [0.0014, 0.0008],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn polytropic_efficiency_from_exponent_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::polytropic_efficiency_from_exponent_u(
        m(1.4, 0.0014),
        m(1.5, 0.0015),
    )
    .unwrap();
    let f = |[k, n]: &[f64; 2]| {
        let r =
            ricemath_fluid_compressible::compression::polytropic_efficiency_from_exponent(*k, *n)
                .unwrap();
        [r]
    };
    check(
        "polytropic_efficiency_from_exponent",
        [1.4, 1.5],
        [0.0014, 0.0015],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn isentropic_efficiency_from_polytropic_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isentropic_efficiency_from_polytropic_u(
        m(4.0, 0.004),
        m(1.4, 0.0014),
        m(0.8, 0.0008),
    )
    .unwrap();
    let f = |[pressure_ratio, k, eta_p]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::compression::isentropic_efficiency_from_polytropic(
            *pressure_ratio,
            *k,
            *eta_p,
        )
        .unwrap();
        [r]
    };
    check(
        "isentropic_efficiency_from_polytropic",
        [4.0, 1.4, 0.8],
        [0.004, 0.0014, 0.0008],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn polytropic_efficiency_from_isentropic_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::polytropic_efficiency_from_isentropic_u(
        m(4.0, 0.004),
        m(1.4, 0.0014),
        m(0.8, 0.0008),
    )
    .unwrap();
    let f = |[pressure_ratio, k, eta_s]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::compression::polytropic_efficiency_from_isentropic(
            *pressure_ratio,
            *k,
            *eta_s,
        )
        .unwrap();
        [r]
    };
    check(
        "polytropic_efficiency_from_isentropic",
        [4.0, 1.4, 0.8],
        [0.004, 0.0014, 0.0008],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn compression_power_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::compression_power_u(
        m(1000.0, 1.0),
        m(2.0, 0.002),
    )
    .unwrap();
    let f = |[work_per_mol, molar_flow]: &[f64; 2]| {
        let r =
            ricemath_fluid_compressible::compression::compression_power(*work_per_mol, *molar_flow)
                .unwrap();
        [r]
    };
    check(
        "compression_power",
        [1000.0, 2.0],
        [1.0, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn compression_power_mass_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::compression_power_mass_u(
        m(1000.0, 1.0),
        m(0.5, 0.0005),
        m(2.0, 0.002),
    )
    .unwrap();
    let f = |[work_per_mol, molar_mass, mass_flow]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::compression::compression_power_mass(
            *work_per_mol,
            *molar_mass,
            *mass_flow,
        )
        .unwrap();
        [r]
    };
    check(
        "compression_power_mass",
        [1000.0, 0.5, 2.0],
        [1.0, 0.0005, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn mass_flow_parameter_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::mass_flow_parameter_u(
        m(0.6, 0.0006),
        m(1.4, 0.0014),
    )
    .unwrap();
    let f = |[mach, k]: &[f64; 2]| {
        let r = ricemath_fluid_compressible::nozzle::mass_flow_parameter(*mach, *k).unwrap();
        [r]
    };
    check(
        "mass_flow_parameter",
        [0.6, 1.4],
        [0.0006, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn choked_flow_parameter_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::choked_flow_parameter_u(m(1.4, 0.0014))
        .unwrap();
    let f = |[k]: &[f64; 1]| {
        let r = ricemath_fluid_compressible::nozzle::choked_flow_parameter(*k).unwrap();
        [r]
    };
    check(
        "choked_flow_parameter",
        [1.4],
        [0.0014],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn mass_flow_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::mass_flow_u(
        m(0.001, 0.000_001),
        m(0.6, 0.0006),
        m(1_000_000.0, 1000.0),
        m(300.0, 0.3),
        m(1.4, 0.0014),
        m(287.05, 0.287_05),
    )
    .unwrap();
    let f = |[area, mach, p0, t0, k, r]: &[f64; 6]| {
        let r =
            ricemath_fluid_compressible::nozzle::mass_flow(*area, *mach, *p0, *t0, *k, *r).unwrap();
        [r]
    };
    check(
        "mass_flow",
        [0.001, 0.6, 1_000_000.0, 300.0, 1.4, 287.05],
        [0.000_001, 0.0006, 1000.0, 0.3, 0.0014, 0.287_05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn throat_area_for_mass_flow_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::throat_area_for_mass_flow_u(
        m(2.3, 0.0023),
        m(1_000_000.0, 1000.0),
        m(300.0, 0.3),
        m(1.4, 0.0014),
        m(287.05, 0.287_05),
    )
    .unwrap();
    let f = |[mdot, p0, t0, k, r]: &[f64; 5]| {
        let r =
            ricemath_fluid_compressible::nozzle::throat_area_for_mass_flow(*mdot, *p0, *t0, *k, *r)
                .unwrap();
        [r]
    };
    check(
        "throat_area_for_mass_flow",
        [2.3, 1_000_000.0, 300.0, 1.4, 287.05],
        [0.0023, 1000.0, 0.3, 0.0014, 0.287_05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn critical_pressure_ratio_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::critical_pressure_ratio_u(m(1.4, 0.0014))
        .unwrap();
    let f = |[k]: &[f64; 1]| {
        let r = ricemath_fluid_compressible::nozzle::critical_pressure_ratio(*k).unwrap();
        [r]
    };
    check(
        "critical_pressure_ratio",
        [1.4],
        [0.0014],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn nozzle_pressure_ratios_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::nozzle_pressure_ratios_u(
        m(2.0, 0.002),
        m(1.4, 0.0014),
    )
    .unwrap();
    let f = |[area_ratio, k]: &[f64; 2]| {
        let r =
            ricemath_fluid_compressible::nozzle::nozzle_pressure_ratios(*area_ratio, *k).unwrap();
        [r.0, r.1, r.2]
    };
    check(
        "nozzle_pressure_ratios",
        [2.0, 1.4],
        [0.002, 0.0014],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn nozzle_shock_location_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::nozzle_shock_location_u(
        m(2.0, 0.002),
        m(0.7, 0.0007),
        m(1.4, 0.0014),
    )
    .unwrap();
    let f = |[area_ratio, back_pressure_ratio, k]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::nozzle::nozzle_shock_location(
            *area_ratio,
            *back_pressure_ratio,
            *k,
        )
        .unwrap();
        [r.0, r.1, r.2, r.3]
    };
    check(
        "nozzle_shock_location",
        [2.0, 0.7, 1.4],
        [0.002, 0.0007, 0.0014],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn thrust_coefficient_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::thrust_coefficient_u(
        m(2.0, 0.002),
        m(0.1, 0.0001),
        m(1.4, 0.0014),
    )
    .unwrap();
    let f = |[area_ratio, ambient_pressure_ratio, k]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::nozzle::thrust_coefficient(
            *area_ratio,
            *ambient_pressure_ratio,
            *k,
        )
        .unwrap();
        [r]
    };
    check(
        "thrust_coefficient",
        [2.0, 0.1, 1.4],
        [0.002, 0.0001, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn characteristic_velocity_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::characteristic_velocity_u(
        m(3000.0, 3.0),
        m(1.2, 0.0012),
        m(400.0, 0.4),
    )
    .unwrap();
    let f = |[t0, k, r]: &[f64; 3]| {
        let r = ricemath_fluid_compressible::nozzle::characteristic_velocity(*t0, *k, *r).unwrap();
        [r]
    };
    check(
        "characteristic_velocity",
        [3000.0, 1.2, 400.0],
        [3.0, 0.0012, 0.4],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn specific_impulse_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::specific_impulse_u(
        m(1.5, 0.0015),
        m(1500.0, 1.5),
    )
    .unwrap();
    let f = |[thrust_coefficient, characteristic_velocity]: &[f64; 2]| {
        let r = ricemath_fluid_compressible::nozzle::specific_impulse(
            *thrust_coefficient,
            *characteristic_velocity,
        )
        .unwrap();
        [r]
    };
    check(
        "specific_impulse",
        [1.5, 1500.0],
        [0.0015, 1.5],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn isothermal_choke_pressure_ratio_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isothermal_choke_pressure_ratio_u(m(
        2.0, 0.002,
    ))
    .unwrap();
    let f = |[loss]: &[f64; 1]| {
        let r =
            ricemath_fluid_compressible::pipe_flow::isothermal_choke_pressure_ratio(*loss).unwrap();
        [r]
    };
    check(
        "isothermal_choke_pressure_ratio",
        [2.0],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn isothermal_outlet_pressure_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isothermal_outlet_pressure_u(
        m(500_000.0, 500.0),
        m(117.12, 0.117_12),
        m(300.0, 0.3),
        m(287.05, 0.287_05),
        m(0.02, 0.000_02),
        m(100.0, 0.1),
        m(0.05, 0.000_05),
    )
    .unwrap();
    let f = |[
        p1,
        mass_flux,
        temperature,
        gas_constant,
        friction_factor,
        length,
        diameter,
    ]: &[f64; 7]| {
        let r = ricemath_fluid_compressible::pipe_flow::isothermal_outlet_pressure(
            *p1,
            *mass_flux,
            *temperature,
            *gas_constant,
            *friction_factor,
            *length,
            *diameter,
        )
        .unwrap();
        [r]
    };
    check(
        "isothermal_outlet_pressure",
        [500_000.0, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05],
        [500.0, 0.117_12, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn isothermal_inlet_pressure_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isothermal_inlet_pressure_u(
        m(450_000.0, 450.0),
        m(117.12, 0.117_12),
        m(300.0, 0.3),
        m(287.05, 0.287_05),
        m(0.02, 0.000_02),
        m(100.0, 0.1),
        m(0.05, 0.000_05),
    )
    .unwrap();
    let f = |[
        p2,
        mass_flux,
        temperature,
        gas_constant,
        friction_factor,
        length,
        diameter,
    ]: &[f64; 7]| {
        let r = ricemath_fluid_compressible::pipe_flow::isothermal_inlet_pressure(
            *p2,
            *mass_flux,
            *temperature,
            *gas_constant,
            *friction_factor,
            *length,
            *diameter,
        )
        .unwrap();
        [r]
    };
    check(
        "isothermal_inlet_pressure",
        [450_000.0, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05],
        [450.0, 0.117_12, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn volumetric_flow_at_reference_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::volumetric_flow_at_reference_u(
        m(1.0, 0.001),
        m(287.05, 0.287_05),
        m(101_325.0, 101.325),
        m(273.15, 0.273_15),
    )
    .unwrap();
    let f = |[
        mass_flow,
        gas_constant,
        reference_pressure,
        reference_temperature,
    ]: &[f64; 4]| {
        let r = ricemath_fluid_compressible::pipe_flow::volumetric_flow_at_reference(
            *mass_flow,
            *gas_constant,
            *reference_pressure,
            *reference_temperature,
        )
        .unwrap();
        [r]
    };
    check(
        "volumetric_flow_at_reference",
        [1.0, 287.05, 101_325.0, 273.15],
        [0.001, 0.287_05, 101.325, 0.273_15],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn isothermal_mass_flux_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::isothermal_mass_flux_u(
        m(500_000.0, 500.0),
        m(450_000.0, 450.0),
        m(300.0, 0.3),
        m(287.05, 0.287_05),
        m(0.02, 0.000_02),
        m(100.0, 0.1),
        m(0.05, 0.000_05),
    )
    .unwrap();
    let f = |[
        p1,
        p2,
        temperature,
        gas_constant,
        friction_factor,
        length,
        diameter,
    ]: &[f64; 7]| {
        let r = ricemath_fluid_compressible::pipe_flow::isothermal_mass_flux(
            *p1,
            *p2,
            *temperature,
            *gas_constant,
            *friction_factor,
            *length,
            *diameter,
        )
        .unwrap();
        [r.mass_flux, r.outlet_pressure]
    };
    check(
        "isothermal_mass_flux",
        [500_000.0, 450_000.0, 300.0, 287.05, 0.02, 100.0, 0.05],
        [500.0, 450.0, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn adiabatic_mass_flux_u_agrees_with_monte_carlo() {
    let r = ricemath_fluid_compressible::uncertain_rest::adiabatic_mass_flux_u(
        m(1.4, 0.0014),
        m(300_000.0, 300.0),
        m(300.0, 0.3),
        m(250_000.0, 250.0),
        m(287.05, 0.287_05),
        m(16.0, 0.016),
    )
    .unwrap();
    let f = |[gamma, p1, t1, p2, gas_constant, loss]: &[f64; 6]| {
        let r = ricemath_fluid_compressible::pipe_flow::adiabatic_mass_flux(
            *gamma,
            *p1,
            *t1,
            *p2,
            *gas_constant,
            *loss,
        )
        .unwrap();
        [
            r.mass_flux,
            r.mach1,
            r.mach2,
            r.temperature2,
            r.outlet_pressure,
        ]
    };
    check(
        "adiabatic_mass_flux",
        [1.4, 300_000.0, 300.0, 250_000.0, 287.05, 16.0],
        [0.0014, 300.0, 0.3, 250.0, 0.287_05, 0.016],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn pipeline_inlet_pressure_u_agrees_with_monte_carlo() {
    use ricemath_fluid_compressible::pipeline::{PipelineFormula, PipelineInput};
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = PipelineInput {
            sg: m(x[0], u[0]),
            t_avg: m(x[1], u[1]),
            length: m(x[2], u[2]),
            diameter: m(x[3], u[3]),
            p1: m(x[4], u[4]),
            p2: m(x[5], u[5]),
            z_avg: m(x[6], u[6]),
            efficiency: m(x[7], u[7]),
            viscosity: m(x[8], u[8]),
            t_std: m(x[9], u[9]),
            p_std: m(x[10], u[10]),
        };
        let r = ricemath_fluid_compressible::pipeline::pipeline_inlet_pressure_u(
            formula,
            &input,
            m(x[11], u[11]),
        )
        .unwrap();
        let f = |[
            sg,
            t_avg,
            length,
            diameter,
            p1,
            p2,
            z_avg,
            efficiency,
            viscosity,
            t_std,
            p_std,
            q,
        ]: &[f64; 12]| {
            let input = PipelineInput {
                sg: *sg,
                t_avg: *t_avg,
                length: *length,
                diameter: *diameter,
                p1: *p1,
                p2: *p2,
                z_avg: *z_avg,
                efficiency: *efficiency,
                viscosity: *viscosity,
                t_std: *t_std,
                p_std: *p_std,
            };
            [
                ricemath_fluid_compressible::pipeline::pipeline_inlet_pressure(formula, &input, *q)
                    .unwrap(),
            ]
        };
        check("pipeline_inlet_pressure", x, u, f, [(r.value, r.std_dev)]);
    }
}

#[test]
fn pipeline_outlet_pressure_u_agrees_with_monte_carlo() {
    use ricemath_fluid_compressible::pipeline::{PipelineFormula, PipelineInput};
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = PipelineInput {
            sg: m(x[0], u[0]),
            t_avg: m(x[1], u[1]),
            length: m(x[2], u[2]),
            diameter: m(x[3], u[3]),
            p1: m(x[4], u[4]),
            p2: m(x[5], u[5]),
            z_avg: m(x[6], u[6]),
            efficiency: m(x[7], u[7]),
            viscosity: m(x[8], u[8]),
            t_std: m(x[9], u[9]),
            p_std: m(x[10], u[10]),
        };
        let r = ricemath_fluid_compressible::pipeline::pipeline_outlet_pressure_u(
            formula,
            &input,
            m(x[11], u[11]),
        )
        .unwrap();
        let f = |[
            sg,
            t_avg,
            length,
            diameter,
            p1,
            p2,
            z_avg,
            efficiency,
            viscosity,
            t_std,
            p_std,
            q,
        ]: &[f64; 12]| {
            let input = PipelineInput {
                sg: *sg,
                t_avg: *t_avg,
                length: *length,
                diameter: *diameter,
                p1: *p1,
                p2: *p2,
                z_avg: *z_avg,
                efficiency: *efficiency,
                viscosity: *viscosity,
                t_std: *t_std,
                p_std: *p_std,
            };
            [
                ricemath_fluid_compressible::pipeline::pipeline_outlet_pressure(
                    formula, &input, *q,
                )
                .unwrap(),
            ]
        };
        check("pipeline_outlet_pressure", x, u, f, [(r.value, r.std_dev)]);
    }
}

#[test]
fn pipeline_length_u_agrees_with_monte_carlo() {
    use ricemath_fluid_compressible::pipeline::{PipelineFormula, PipelineInput};
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = PipelineInput {
            sg: m(x[0], u[0]),
            t_avg: m(x[1], u[1]),
            length: m(x[2], u[2]),
            diameter: m(x[3], u[3]),
            p1: m(x[4], u[4]),
            p2: m(x[5], u[5]),
            z_avg: m(x[6], u[6]),
            efficiency: m(x[7], u[7]),
            viscosity: m(x[8], u[8]),
            t_std: m(x[9], u[9]),
            p_std: m(x[10], u[10]),
        };
        let r = ricemath_fluid_compressible::pipeline::pipeline_length_u(
            formula,
            &input,
            m(x[11], u[11]),
        )
        .unwrap();
        let f = |[
            sg,
            t_avg,
            length,
            diameter,
            p1,
            p2,
            z_avg,
            efficiency,
            viscosity,
            t_std,
            p_std,
            q,
        ]: &[f64; 12]| {
            let input = PipelineInput {
                sg: *sg,
                t_avg: *t_avg,
                length: *length,
                diameter: *diameter,
                p1: *p1,
                p2: *p2,
                z_avg: *z_avg,
                efficiency: *efficiency,
                viscosity: *viscosity,
                t_std: *t_std,
                p_std: *p_std,
            };
            [
                ricemath_fluid_compressible::pipeline::pipeline_length(formula, &input, *q)
                    .unwrap(),
            ]
        };
        check("pipeline_length", x, u, f, [(r.value, r.std_dev)]);
    }
}

#[test]
fn pipeline_diameter_u_agrees_with_monte_carlo() {
    use ricemath_fluid_compressible::pipeline::{PipelineFormula, PipelineInput};
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = PipelineInput {
            sg: m(x[0], u[0]),
            t_avg: m(x[1], u[1]),
            length: m(x[2], u[2]),
            diameter: m(x[3], u[3]),
            p1: m(x[4], u[4]),
            p2: m(x[5], u[5]),
            z_avg: m(x[6], u[6]),
            efficiency: m(x[7], u[7]),
            viscosity: m(x[8], u[8]),
            t_std: m(x[9], u[9]),
            p_std: m(x[10], u[10]),
        };
        let r = ricemath_fluid_compressible::pipeline::pipeline_diameter_u(
            formula,
            &input,
            m(x[11], u[11]),
        )
        .unwrap();
        let f = |[
            sg,
            t_avg,
            length,
            diameter,
            p1,
            p2,
            z_avg,
            efficiency,
            viscosity,
            t_std,
            p_std,
            q,
        ]: &[f64; 12]| {
            let input = PipelineInput {
                sg: *sg,
                t_avg: *t_avg,
                length: *length,
                diameter: *diameter,
                p1: *p1,
                p2: *p2,
                z_avg: *z_avg,
                efficiency: *efficiency,
                viscosity: *viscosity,
                t_std: *t_std,
                p_std: *p_std,
            };
            [
                ricemath_fluid_compressible::pipeline::pipeline_diameter(formula, &input, *q)
                    .unwrap(),
            ]
        };
        check("pipeline_diameter", x, u, f, [(r.value, r.std_dev)]);
    }
}
