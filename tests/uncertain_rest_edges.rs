//! Edge behavior of the independent measured forms.
use ricemath_fluid_compressible::pipeline::{self, PipelineFormula, PipelineInput};
use ricemath_fluid_compressible::uncertain::{Measured, Uncertain, UncertainError, WarningKind};
use ricemath_fluid_compressible::{compression, nozzle, pipe_flow};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn analytic_product_and_quotient_rules_match() {
    let power = compression::compression_power_u(m(1000.0, 2.0), m(3.0, 0.01)).unwrap();
    assert_eq!(power.value.to_bits(), 3000.0_f64.to_bits());
    assert!((power.std_dev - libm::hypot(6.0, 10.0)).abs() < 1e-12);
    let power =
        compression::compression_power_mass_u(m(1000.0, 2.0), m(0.5, 0.001), m(3.0, 0.01)).unwrap();
    let expected = libm::sqrt(12.0_f64.powi(2) + 12.0_f64.powi(2) + 20.0_f64.powi(2));
    assert!((power.std_dev - expected).abs() < 1e-12);
    let flow = pipe_flow::volumetric_flow_at_reference_u(
        m(0.0, 0.01),
        m(287.0, 0.0),
        m(100_000.0, 0.0),
        m(300.0, 0.0),
    )
    .unwrap();
    assert_eq!(flow.value.to_bits(), 0.0_f64.to_bits());
    assert!((flow.std_dev - 0.01 * 287.0 * 300.0 / 100_000.0).abs() < 1e-14);
}

#[test]
fn exact_inputs_skip_a_singular_derivative() {
    let r = pipe_flow::isothermal_choke_pressure_ratio_u(m(0.0, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pipe_flow::isothermal_choke_pressure_ratio(0.0_f64)
            .unwrap()
            .to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    assert!(matches!(
        pipe_flow::isothermal_choke_pressure_ratio_u(m(0.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
}

#[test]
fn invalid_plain_inputs_are_reported_before_slopes() {
    assert!(matches!(
        nozzle::critical_pressure_ratio_u(m(1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        compression::polytropic_exponent_u(m(1.4, 0.001), m(0.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        pipe_flow::isothermal_mass_flux_u(
            m(100_000.0, 0.0),
            m(200_000.0, 0.0),
            m(300.0, 0.0),
            m(287.0, 0.0),
            m(0.02, 0.0),
            m(100.0, 0.0),
            m(0.05, 0.0)
        ),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn nearby_domain_boundaries_warn() {
    let r = nozzle::critical_pressure_ratio_u(m(1.001, 0.001)).unwrap();
    let warning = r.warning.unwrap();
    assert_eq!(warning.kind, WarningKind::NearLimit);
    assert_eq!(warning.input, "k");
    let r = compression::compression_power_u(m(1.0, 0.6), m(2.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "work_per_mol");
}

fn pipeline_input() -> PipelineInput<Measured<f64>> {
    PipelineInput {
        sg: m(0.6, 0.0),
        t_avg: m(300.0, 0.0),
        length: m(1000.0, 0.0),
        diameter: m(0.3, 0.0),
        p1: m(500_000.0, 0.0),
        p2: m(400_000.0, 0.0),
        z_avg: m(0.9, 0.0),
        efficiency: m(0.9, 0.0),
        viscosity: m(0.000_01, 0.0),
        t_std: m(288.7, 0.0),
        p_std: m(101_325.0, 0.0),
    }
}

type Inverse = fn(
    PipelineFormula,
    &PipelineInput<Measured<f64>>,
    Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;

#[test]
fn pipeline_inverse_ignores_the_solved_field() {
    let inverses: [Inverse; 4] = [
        pipeline::pipeline_inlet_pressure_u,
        pipeline::pipeline_outlet_pressure_u,
        pipeline::pipeline_length_u,
        pipeline::pipeline_diameter_u,
    ];
    for (i, inverse) in inverses.into_iter().enumerate() {
        let mut input = pipeline_input();
        let before = inverse(PipelineFormula::Weymouth, &input, m(2.0, 0.0)).unwrap();
        match i {
            0 => input.p1 = m(-1.0, 1000.0),
            1 => input.p2 = m(-1.0, 1000.0),
            2 => input.length = m(-1.0, 1000.0),
            _ => input.diameter = m(-1.0, 1000.0),
        }
        let after = inverse(PipelineFormula::Weymouth, &input, m(2.0, 0.0)).unwrap();
        assert_eq!(before.value.to_bits(), after.value.to_bits());
        assert_eq!(after.std_dev, 0.0);
        assert!(after.warning.is_none());
    }
}

#[test]
fn nozzle_classification_has_a_written_reason() {
    let list = include_str!("../docs/number-forms/nozzle.tsv");
    let row = list
        .lines()
        .find(|l| l.starts_with("nozzle_regime\t"))
        .unwrap();
    assert!(row.contains("uncertain: the result is a classification, not a real number"));
}
