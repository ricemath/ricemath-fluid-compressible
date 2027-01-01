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
/// # Example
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
/// # References
///
/// - Same method as `pipeline_inlet_pressure`.
pub fn pipeline_inlet_pressure_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = PipelineInput {
        sg: input.sg.value(),
        t_avg: input.t_avg.value(),
        length: input.length.value(),
        diameter: input.diameter.value(),
        p1: input.p1.value(),
        p2: input.p2.value(),
        z_avg: input.z_avg.value(),
        efficiency: input.efficiency.value(),
        viscosity: input.viscosity.value(),
        t_std: input.t_std.value(),
        p_std: input.p_std.value(),
    };
    let plain_result = crate::pipeline::pipeline_inlet_pressure(formula, &plain, q.value())?;
    let x = [
        input.sg.value().to_f64(),
        input.t_avg.value().to_f64(),
        input.length.value().to_f64(),
        input.diameter.value().to_f64(),
        input.p1.value().to_f64(),
        input.p2.value().to_f64(),
        input.z_avg.value().to_f64(),
        input.efficiency.value().to_f64(),
        input.viscosity.value().to_f64(),
        input.t_std.value().to_f64(),
        input.p_std.value().to_f64(),
        q.value().to_f64(),
    ];
    let u = [
        input.sg.std_dev().to_f64(),
        input.t_avg.std_dev().to_f64(),
        input.length.std_dev().to_f64(),
        input.diameter.std_dev().to_f64(),
        input.p1.std_dev().to_f64(),
        input.p2.std_dev().to_f64(),
        input.z_avg.std_dev().to_f64(),
        input.efficiency.std_dev().to_f64(),
        input.viscosity.std_dev().to_f64(),
        input.t_std.std_dev().to_f64(),
        input.p_std.std_dev().to_f64(),
        q.std_dev().to_f64(),
    ];
    let ([d], warning) = std_devs(
        |[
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
            let plain = PipelineInput {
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
            crate::pipeline::pipeline_inlet_pressure(formula, &plain, *q)
                .ok()
                .map(|r| [r])
        },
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
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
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
/// # Example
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
/// # References
///
/// - Same method as `pipeline_outlet_pressure`.
pub fn pipeline_outlet_pressure_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = PipelineInput {
        sg: input.sg.value(),
        t_avg: input.t_avg.value(),
        length: input.length.value(),
        diameter: input.diameter.value(),
        p1: input.p1.value(),
        p2: input.p2.value(),
        z_avg: input.z_avg.value(),
        efficiency: input.efficiency.value(),
        viscosity: input.viscosity.value(),
        t_std: input.t_std.value(),
        p_std: input.p_std.value(),
    };
    let plain_result = crate::pipeline::pipeline_outlet_pressure(formula, &plain, q.value())?;
    let x = [
        input.sg.value().to_f64(),
        input.t_avg.value().to_f64(),
        input.length.value().to_f64(),
        input.diameter.value().to_f64(),
        input.p1.value().to_f64(),
        input.p2.value().to_f64(),
        input.z_avg.value().to_f64(),
        input.efficiency.value().to_f64(),
        input.viscosity.value().to_f64(),
        input.t_std.value().to_f64(),
        input.p_std.value().to_f64(),
        q.value().to_f64(),
    ];
    let u = [
        input.sg.std_dev().to_f64(),
        input.t_avg.std_dev().to_f64(),
        input.length.std_dev().to_f64(),
        input.diameter.std_dev().to_f64(),
        input.p1.std_dev().to_f64(),
        input.p2.std_dev().to_f64(),
        input.z_avg.std_dev().to_f64(),
        input.efficiency.std_dev().to_f64(),
        input.viscosity.std_dev().to_f64(),
        input.t_std.std_dev().to_f64(),
        input.p_std.std_dev().to_f64(),
        q.std_dev().to_f64(),
    ];
    let ([d], warning) = std_devs(
        |[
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
            let plain = PipelineInput {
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
            crate::pipeline::pipeline_outlet_pressure(formula, &plain, *q)
                .ok()
                .map(|r| [r])
        },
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
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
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
/// # Example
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
/// # References
///
/// - Same method as `pipeline_length`.
pub fn pipeline_length_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = PipelineInput {
        sg: input.sg.value(),
        t_avg: input.t_avg.value(),
        length: input.length.value(),
        diameter: input.diameter.value(),
        p1: input.p1.value(),
        p2: input.p2.value(),
        z_avg: input.z_avg.value(),
        efficiency: input.efficiency.value(),
        viscosity: input.viscosity.value(),
        t_std: input.t_std.value(),
        p_std: input.p_std.value(),
    };
    let plain_result = crate::pipeline::pipeline_length(formula, &plain, q.value())?;
    let x = [
        input.sg.value().to_f64(),
        input.t_avg.value().to_f64(),
        input.length.value().to_f64(),
        input.diameter.value().to_f64(),
        input.p1.value().to_f64(),
        input.p2.value().to_f64(),
        input.z_avg.value().to_f64(),
        input.efficiency.value().to_f64(),
        input.viscosity.value().to_f64(),
        input.t_std.value().to_f64(),
        input.p_std.value().to_f64(),
        q.value().to_f64(),
    ];
    let u = [
        input.sg.std_dev().to_f64(),
        input.t_avg.std_dev().to_f64(),
        input.length.std_dev().to_f64(),
        input.diameter.std_dev().to_f64(),
        input.p1.std_dev().to_f64(),
        input.p2.std_dev().to_f64(),
        input.z_avg.std_dev().to_f64(),
        input.efficiency.std_dev().to_f64(),
        input.viscosity.std_dev().to_f64(),
        input.t_std.std_dev().to_f64(),
        input.p_std.std_dev().to_f64(),
        q.std_dev().to_f64(),
    ];
    let ([d], warning) = std_devs(
        |[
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
            let plain = PipelineInput {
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
            crate::pipeline::pipeline_length(formula, &plain, *q)
                .ok()
                .map(|r| [r])
        },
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
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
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
/// # Example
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
/// # References
///
/// - Same method as `pipeline_diameter`.
pub fn pipeline_diameter_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<Measured<T>>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = PipelineInput {
        sg: input.sg.value(),
        t_avg: input.t_avg.value(),
        length: input.length.value(),
        diameter: input.diameter.value(),
        p1: input.p1.value(),
        p2: input.p2.value(),
        z_avg: input.z_avg.value(),
        efficiency: input.efficiency.value(),
        viscosity: input.viscosity.value(),
        t_std: input.t_std.value(),
        p_std: input.p_std.value(),
    };
    let plain_result = crate::pipeline::pipeline_diameter(formula, &plain, q.value())?;
    let x = [
        input.sg.value().to_f64(),
        input.t_avg.value().to_f64(),
        input.length.value().to_f64(),
        input.diameter.value().to_f64(),
        input.p1.value().to_f64(),
        input.p2.value().to_f64(),
        input.z_avg.value().to_f64(),
        input.efficiency.value().to_f64(),
        input.viscosity.value().to_f64(),
        input.t_std.value().to_f64(),
        input.p_std.value().to_f64(),
        q.value().to_f64(),
    ];
    let u = [
        input.sg.std_dev().to_f64(),
        input.t_avg.std_dev().to_f64(),
        input.length.std_dev().to_f64(),
        input.diameter.std_dev().to_f64(),
        input.p1.std_dev().to_f64(),
        input.p2.std_dev().to_f64(),
        input.z_avg.std_dev().to_f64(),
        input.efficiency.std_dev().to_f64(),
        input.viscosity.std_dev().to_f64(),
        input.t_std.std_dev().to_f64(),
        input.p_std.std_dev().to_f64(),
        q.std_dev().to_f64(),
    ];
    let ([d], warning) = std_devs(
        |[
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
            let plain = PipelineInput {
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
            crate::pipeline::pipeline_diameter(formula, &plain, *q)
                .ok()
                .map(|r| [r])
        },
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
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}
