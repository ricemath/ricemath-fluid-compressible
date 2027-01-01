//! Measured forms of the four pipeline inverses.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::pipeline::{PipelineFormula, PipelineInput};
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// [`pipeline_inlet_pressure`](crate::pipeline::pipeline_inlet_pressure) for independent measured fields and flow.
///
/// The ignored field of the plain inverse is also ignored here. Units and range
/// follow the plain function. Input fields may be exact using `Measured::exact`.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Plain input errors, or unavailable when no single finite slope exists.
///
/// # Usage
///
/// Pass independent measured pipeline fields and the measured flow to the inverse.
/// The solved field is ignored, just as in the plain function.
///
/// # Examples
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineInput, PipelineFormula};
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v| Measured::new(v, v * 0.001).unwrap();
/// let input = PipelineInput { sg: m(0.6), t_avg: m(300.0), length: m(1000.0),
///     diameter: m(0.3), p1: m(500000.0), p2: m(400000.0), z_avg: m(0.9),
///     efficiency: m(0.9), viscosity: m(0.00001), t_std: m(288.7), p_std: m(101325.0) };
/// let r = ricemath_fluid_compressible::pipeline::pipeline_inlet_pressure_u(
///     PipelineFormula::Weymouth, &input, m(2.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`pipeline_inlet_pressure`](crate::pipeline::pipeline_inlet_pressure) for the plain inverse.
/// - [`Measured`] for independent inputs with a standard deviation.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_inlet_pressure_u`.
pub fn pipeline_inlet_pressure_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        input.sg,
        input.t_avg,
        input.length,
        input.diameter,
        input.p1,
        input.p2,
        input.z_avg,
        input.efficiency,
        input.viscosity,
        input.t_std,
        input.p_std,
        q,
    ];
    let plain = from_array(&inputs.map(|m| m.value()));
    let value = crate::pipeline::pipeline_inlet_pressure(formula, &plain, q.value())?;
    propagate(value, inputs, |x| {
        crate::pipeline::pipeline_inlet_pressure(formula, &from_array(x), x[11])
    })
}

/// [`pipeline_outlet_pressure`](crate::pipeline::pipeline_outlet_pressure) for independent measured fields and flow.
///
/// The ignored field of the plain inverse is also ignored here. Units and range
/// follow the plain function. Input fields may be exact using `Measured::exact`.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Plain input errors, or unavailable when no single finite slope exists.
///
/// # Usage
///
/// Pass independent measured pipeline fields and the measured flow to the inverse.
/// The solved field is ignored, just as in the plain function.
///
/// # Examples
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineInput, PipelineFormula};
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v| Measured::new(v, v * 0.001).unwrap();
/// let input = PipelineInput { sg: m(0.6), t_avg: m(300.0), length: m(1000.0),
///     diameter: m(0.3), p1: m(500000.0), p2: m(400000.0), z_avg: m(0.9),
///     efficiency: m(0.9), viscosity: m(0.00001), t_std: m(288.7), p_std: m(101325.0) };
/// let r = ricemath_fluid_compressible::pipeline::pipeline_outlet_pressure_u(
///     PipelineFormula::Weymouth, &input, m(2.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`pipeline_outlet_pressure`](crate::pipeline::pipeline_outlet_pressure) for the plain inverse.
/// - [`Measured`] for independent inputs with a standard deviation.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_outlet_pressure_u`.
pub fn pipeline_outlet_pressure_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        input.sg,
        input.t_avg,
        input.length,
        input.diameter,
        input.p1,
        input.p2,
        input.z_avg,
        input.efficiency,
        input.viscosity,
        input.t_std,
        input.p_std,
        q,
    ];
    let plain = from_array(&inputs.map(|m| m.value()));
    let value = crate::pipeline::pipeline_outlet_pressure(formula, &plain, q.value())?;
    propagate(value, inputs, |x| {
        crate::pipeline::pipeline_outlet_pressure(formula, &from_array(x), x[11])
    })
}

/// [`pipeline_length`](crate::pipeline::pipeline_length) for independent measured fields and flow.
///
/// The ignored field of the plain inverse is also ignored here. Units and range
/// follow the plain function. Input fields may be exact using `Measured::exact`.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Plain input errors, or unavailable when no single finite slope exists.
///
/// # Usage
///
/// Pass independent measured pipeline fields and the measured flow to the inverse.
/// The solved field is ignored, just as in the plain function.
///
/// # Examples
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineInput, PipelineFormula};
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v| Measured::new(v, v * 0.001).unwrap();
/// let input = PipelineInput { sg: m(0.6), t_avg: m(300.0), length: m(1000.0),
///     diameter: m(0.3), p1: m(500000.0), p2: m(400000.0), z_avg: m(0.9),
///     efficiency: m(0.9), viscosity: m(0.00001), t_std: m(288.7), p_std: m(101325.0) };
/// let r = ricemath_fluid_compressible::pipeline::pipeline_length_u(
///     PipelineFormula::Weymouth, &input, m(2.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`pipeline_length`](crate::pipeline::pipeline_length) for the plain inverse.
/// - [`Measured`] for independent inputs with a standard deviation.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_length_u`.
pub fn pipeline_length_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        input.sg,
        input.t_avg,
        input.length,
        input.diameter,
        input.p1,
        input.p2,
        input.z_avg,
        input.efficiency,
        input.viscosity,
        input.t_std,
        input.p_std,
        q,
    ];
    let plain = from_array(&inputs.map(|m| m.value()));
    let value = crate::pipeline::pipeline_length(formula, &plain, q.value())?;
    propagate(value, inputs, |x| {
        crate::pipeline::pipeline_length(formula, &from_array(x), x[11])
    })
}

/// [`pipeline_diameter`](crate::pipeline::pipeline_diameter) for independent measured fields and flow.
///
/// The ignored field of the plain inverse is also ignored here. Units and range
/// follow the plain function. Input fields may be exact using `Measured::exact`.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Plain input errors, or unavailable when no single finite slope exists.
///
/// # Usage
///
/// Pass independent measured pipeline fields and the measured flow to the inverse.
/// The solved field is ignored, just as in the plain function.
///
/// # Examples
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineInput, PipelineFormula};
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v| Measured::new(v, v * 0.001).unwrap();
/// let input = PipelineInput { sg: m(0.6), t_avg: m(300.0), length: m(1000.0),
///     diameter: m(0.3), p1: m(500000.0), p2: m(400000.0), z_avg: m(0.9),
///     efficiency: m(0.9), viscosity: m(0.00001), t_std: m(288.7), p_std: m(101325.0) };
/// let r = ricemath_fluid_compressible::pipeline::pipeline_diameter_u(
///     PipelineFormula::Weymouth, &input, m(2.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`pipeline_diameter`](crate::pipeline::pipeline_diameter) for the plain inverse.
/// - [`Measured`] for independent inputs with a standard deviation.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#pipeline_diameter_u`.
pub fn pipeline_diameter_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        input.sg,
        input.t_avg,
        input.length,
        input.diameter,
        input.p1,
        input.p2,
        input.z_avg,
        input.efficiency,
        input.viscosity,
        input.t_std,
        input.p_std,
        q,
    ];
    let plain = from_array(&inputs.map(|m| m.value()));
    let value = crate::pipeline::pipeline_diameter(formula, &plain, q.value())?;
    propagate(value, inputs, |x| {
        crate::pipeline::pipeline_diameter(formula, &from_array(x), x[11])
    })
}

fn from_array<T: Copy>(x: &[T; 12]) -> PipelineInput<T> {
    let [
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
        _,
    ] = *x;
    PipelineInput {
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
    }
}

fn propagate<T: Float>(
    value: T,
    inputs: [Measured<T>; 12],
    f: impl Fn(&[f64; 12]) -> Result<f64, crate::Error>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = inputs.map(|m| m.value().to_f64());
    let u = inputs.map(|m| m.std_dev().to_f64());
    let ([d], warning) = std_devs(
        |x| f(x).ok().map(|r| [r]),
        &[
            "sg",
            "t_avg",
            "length",
            "diameter",
            "p1",
            "p2",
            "z_avg",
            "efficiency",
            "viscosity",
            "t_std",
            "p_std",
            "q",
        ],
        &x,
        &u,
    )?;
    Ok(Uncertain {
        value,
        std_dev: T::from_f64(d),
        warning,
    })
}
