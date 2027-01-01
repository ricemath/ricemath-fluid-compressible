// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Measured forms with checked numerical slopes for independent inputs.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// [`isentropic_t_rise_compression`](crate::compression::isentropic_t_rise_compression) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isentropic_t_rise_compression_u(m(300.0, 0.3), m(100_000.0, 100.0), m(500_000.0, 500.0), m(1.4, 0.0014), m(0.8, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isentropic_t_rise_compression_u`.
pub fn isentropic_t_rise_compression_u<T: Float>(
    t1: Measured<T>,
    p1: Measured<T>,
    p2: Measured<T>,
    k: Measured<T>,
    eta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::isentropic_t_rise_compression(
            t1.value(),
            p1.value(),
            p2.value(),
            k.value(),
            eta.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[t1, p1, p2, k, eta]: &[f64; 5]| {
            crate::compression::isentropic_t_rise_compression(*t1, *p1, *p2, *k, *eta)
                .ok()
                .map(|r| [r])
        },
        &["t1", "p1", "p2", "k", "eta"],
        &[
            t1.value().to_f64(),
            p1.value().to_f64(),
            p2.value().to_f64(),
            k.value().to_f64(),
            eta.value().to_f64(),
        ],
        &[
            t1.std_dev().to_f64(),
            p1.std_dev().to_f64(),
            p2.std_dev().to_f64(),
            k.std_dev().to_f64(),
            eta.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`polytropic_exponent`](crate::compression::polytropic_exponent) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::polytropic_exponent_u(m(1.4, 0.0014), m(0.8, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_exponent_u`.
pub fn polytropic_exponent_u<T: Float>(
    k: Measured<T>,
    eta_p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::polytropic_exponent(k.value(), eta_p.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[k, eta_p]: &[f64; 2]| {
            crate::compression::polytropic_exponent(*k, *eta_p)
                .ok()
                .map(|r| [r])
        },
        &["k", "eta_p"],
        &[k.value().to_f64(), eta_p.value().to_f64()],
        &[k.std_dev().to_f64(), eta_p.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`polytropic_efficiency_from_exponent`](crate::compression::polytropic_efficiency_from_exponent) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::polytropic_efficiency_from_exponent_u(m(1.4, 0.0014), m(1.5, 0.0015)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_efficiency_from_exponent_u`.
pub fn polytropic_efficiency_from_exponent_u<T: Float>(
    k: Measured<T>,
    n: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::polytropic_efficiency_from_exponent(k.value(), n.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[k, n]: &[f64; 2]| {
            crate::compression::polytropic_efficiency_from_exponent(*k, *n)
                .ok()
                .map(|r| [r])
        },
        &["k", "n"],
        &[k.value().to_f64(), n.value().to_f64()],
        &[k.std_dev().to_f64(), n.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`isentropic_efficiency_from_polytropic`](crate::compression::isentropic_efficiency_from_polytropic) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isentropic_efficiency_from_polytropic_u(m(4.0, 0.004), m(1.4, 0.0014), m(0.8, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isentropic_efficiency_from_polytropic_u`.
pub fn isentropic_efficiency_from_polytropic_u<T: Float>(
    pressure_ratio: Measured<T>,
    k: Measured<T>,
    eta_p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::isentropic_efficiency_from_polytropic(
            pressure_ratio.value(),
            k.value(),
            eta_p.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[pressure_ratio, k, eta_p]: &[f64; 3]| {
            crate::compression::isentropic_efficiency_from_polytropic(*pressure_ratio, *k, *eta_p)
                .ok()
                .map(|r| [r])
        },
        &["pressure_ratio", "k", "eta_p"],
        &[
            pressure_ratio.value().to_f64(),
            k.value().to_f64(),
            eta_p.value().to_f64(),
        ],
        &[
            pressure_ratio.std_dev().to_f64(),
            k.std_dev().to_f64(),
            eta_p.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`polytropic_efficiency_from_isentropic`](crate::compression::polytropic_efficiency_from_isentropic) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::polytropic_efficiency_from_isentropic_u(m(4.0, 0.004), m(1.4, 0.0014), m(0.8, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#polytropic_efficiency_from_isentropic_u`.
pub fn polytropic_efficiency_from_isentropic_u<T: Float>(
    pressure_ratio: Measured<T>,
    k: Measured<T>,
    eta_s: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::polytropic_efficiency_from_isentropic(
            pressure_ratio.value(),
            k.value(),
            eta_s.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[pressure_ratio, k, eta_s]: &[f64; 3]| {
            crate::compression::polytropic_efficiency_from_isentropic(*pressure_ratio, *k, *eta_s)
                .ok()
                .map(|r| [r])
        },
        &["pressure_ratio", "k", "eta_s"],
        &[
            pressure_ratio.value().to_f64(),
            k.value().to_f64(),
            eta_s.value().to_f64(),
        ],
        &[
            pressure_ratio.std_dev().to_f64(),
            k.std_dev().to_f64(),
            eta_s.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`compression_power`](crate::compression::compression_power) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::compression_power_u(m(1000.0, 1.0), m(2.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#compression_power_u`.
pub fn compression_power_u<T: Float>(
    work_per_mol: Measured<T>,
    molar_flow: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::compression_power(work_per_mol.value(), molar_flow.value())?;
        [r]
    };

    let inputs = [work_per_mol, molar_flow];
    let [work_per_mol, molar_flow] = inputs.map(|m| m.value().to_f64());
    Ok(crate::uncertain::finish(
        plain_result[0],
        [molar_flow, work_per_mol],
        inputs.map(|m| m.value()),
        inputs.map(|m| m.std_dev()),
        None,
        ["work_per_mol", "molar_flow"],
        [Some((0.0, true)), Some((0.0, true))],
    )?
    .output)
}

/// [`compression_power_mass`](crate::compression::compression_power_mass) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::compression_power_mass_u(m(1000.0, 1.0), m(0.5, 0.0005), m(2.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#compression_power_mass_u`.
pub fn compression_power_mass_u<T: Float>(
    work_per_mol: Measured<T>,
    molar_mass: Measured<T>,
    mass_flow: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::compression::compression_power_mass(
            work_per_mol.value(),
            molar_mass.value(),
            mass_flow.value(),
        )?;
        [r]
    };

    let inputs = [work_per_mol, molar_mass, mass_flow];
    let [work_per_mol, molar_mass, mass_flow] = inputs.map(|m| m.value().to_f64());
    Ok(crate::uncertain::finish(
        plain_result[0],
        [
            mass_flow / molar_mass,
            -work_per_mol * mass_flow / (molar_mass * molar_mass),
            work_per_mol / molar_mass,
        ],
        inputs.map(|m| m.value()),
        inputs.map(|m| m.std_dev()),
        None,
        ["work_per_mol", "molar_mass", "mass_flow"],
        [Some((0.0, true)), Some((0.0, true)), Some((0.0, true))],
    )?
    .output)
}

/// [`mass_flow_parameter`](crate::nozzle::mass_flow_parameter) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::mass_flow_parameter_u(m(0.6, 0.0006), m(1.4, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#mass_flow_parameter_u`.
pub fn mass_flow_parameter_u<T: Float>(
    mach: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::mass_flow_parameter(mach.value(), k.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[mach, k]: &[f64; 2]| {
            crate::nozzle::mass_flow_parameter(*mach, *k)
                .ok()
                .map(|r| [r])
        },
        &["mach", "k"],
        &[mach.value().to_f64(), k.value().to_f64()],
        &[mach.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`choked_flow_parameter`](crate::nozzle::choked_flow_parameter) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::choked_flow_parameter_u(m(1.4, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#choked_flow_parameter_u`.
pub fn choked_flow_parameter_u<T: Float>(k: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::choked_flow_parameter(k.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[k]: &[f64; 1]| crate::nozzle::choked_flow_parameter(*k).ok().map(|r| [r]),
        &["k"],
        &[k.value().to_f64()],
        &[k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`mass_flow`](crate::nozzle::mass_flow) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::mass_flow_u(m(0.001, 0.000_001), m(0.6, 0.0006), m(1_000_000.0, 1000.0), m(300.0, 0.3), m(1.4, 0.0014), m(287.05, 0.287_05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#mass_flow_u`.
pub fn mass_flow_u<T: Float>(
    area: Measured<T>,
    mach: Measured<T>,
    p0: Measured<T>,
    t0: Measured<T>,
    k: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::mass_flow(
            area.value(),
            mach.value(),
            p0.value(),
            t0.value(),
            k.value(),
            r.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[area, mach, p0, t0, k, r]: &[f64; 6]| {
            crate::nozzle::mass_flow(*area, *mach, *p0, *t0, *k, *r)
                .ok()
                .map(|r| [r])
        },
        &["area", "mach", "p0", "t0", "k", "r"],
        &[
            area.value().to_f64(),
            mach.value().to_f64(),
            p0.value().to_f64(),
            t0.value().to_f64(),
            k.value().to_f64(),
            r.value().to_f64(),
        ],
        &[
            area.std_dev().to_f64(),
            mach.std_dev().to_f64(),
            p0.std_dev().to_f64(),
            t0.std_dev().to_f64(),
            k.std_dev().to_f64(),
            r.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`throat_area_for_mass_flow`](crate::nozzle::throat_area_for_mass_flow) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::throat_area_for_mass_flow_u(m(2.3, 0.0023), m(1_000_000.0, 1000.0), m(300.0, 0.3), m(1.4, 0.0014), m(287.05, 0.287_05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#throat_area_for_mass_flow_u`.
pub fn throat_area_for_mass_flow_u<T: Float>(
    mdot: Measured<T>,
    p0: Measured<T>,
    t0: Measured<T>,
    k: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::throat_area_for_mass_flow(
            mdot.value(),
            p0.value(),
            t0.value(),
            k.value(),
            r.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[mdot, p0, t0, k, r]: &[f64; 5]| {
            crate::nozzle::throat_area_for_mass_flow(*mdot, *p0, *t0, *k, *r)
                .ok()
                .map(|r| [r])
        },
        &["mdot", "p0", "t0", "k", "r"],
        &[
            mdot.value().to_f64(),
            p0.value().to_f64(),
            t0.value().to_f64(),
            k.value().to_f64(),
            r.value().to_f64(),
        ],
        &[
            mdot.std_dev().to_f64(),
            p0.std_dev().to_f64(),
            t0.std_dev().to_f64(),
            k.std_dev().to_f64(),
            r.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`critical_pressure_ratio`](crate::nozzle::critical_pressure_ratio) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::critical_pressure_ratio_u(m(1.4, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#critical_pressure_ratio_u`.
pub fn critical_pressure_ratio_u<T: Float>(k: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::critical_pressure_ratio(k.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[k]: &[f64; 1]| crate::nozzle::critical_pressure_ratio(*k).ok().map(|r| [r]),
        &["k"],
        &[k.value().to_f64()],
        &[k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`nozzle_pressure_ratios`](crate::nozzle::nozzle_pressure_ratios) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::nozzle_pressure_ratios_u(m(2.0, 0.002), m(1.4, 0.0014)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#nozzle_pressure_ratios_u`.
pub fn nozzle_pressure_ratios_u<T: Float>(
    area_ratio: Measured<T>,
    k: Measured<T>,
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let plain_result = {
        let r = crate::nozzle::nozzle_pressure_ratios(area_ratio.value(), k.value())?;
        [r.0, r.1, r.2]
    };

    let (spread, warning) = std_devs(
        |[area_ratio, k]: &[f64; 2]| {
            crate::nozzle::nozzle_pressure_ratios(*area_ratio, *k)
                .ok()
                .map(|r| [r.0, r.1, r.2])
        },
        &["area_ratio", "k"],
        &[area_ratio.value().to_f64(), k.value().to_f64()],
        &[area_ratio.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let mut out = plain_result.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning,
    });
    for (o, d) in out.iter_mut().zip(spread) {
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`nozzle_shock_location`](crate::nozzle::nozzle_shock_location) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::nozzle_shock_location_u(m(2.0, 0.002), m(0.7, 0.0007), m(1.4, 0.0014)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#nozzle_shock_location_u`.
pub fn nozzle_shock_location_u<T: Float>(
    area_ratio: Measured<T>,
    back_pressure_ratio: Measured<T>,
    k: Measured<T>,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let plain_result = {
        let r = crate::nozzle::nozzle_shock_location(
            area_ratio.value(),
            back_pressure_ratio.value(),
            k.value(),
        )?;
        [r.0, r.1, r.2, r.3]
    };

    let (spread, warning) = std_devs(
        |[area_ratio, back_pressure_ratio, k]: &[f64; 3]| {
            crate::nozzle::nozzle_shock_location(*area_ratio, *back_pressure_ratio, *k)
                .ok()
                .map(|r| [r.0, r.1, r.2, r.3])
        },
        &["area_ratio", "back_pressure_ratio", "k"],
        &[
            area_ratio.value().to_f64(),
            back_pressure_ratio.value().to_f64(),
            k.value().to_f64(),
        ],
        &[
            area_ratio.std_dev().to_f64(),
            back_pressure_ratio.std_dev().to_f64(),
            k.std_dev().to_f64(),
        ],
    )?;
    let mut out = plain_result.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning,
    });
    for (o, d) in out.iter_mut().zip(spread) {
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`thrust_coefficient`](crate::nozzle::thrust_coefficient) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::thrust_coefficient_u(m(2.0, 0.002), m(0.1, 0.0001), m(1.4, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#thrust_coefficient_u`.
pub fn thrust_coefficient_u<T: Float>(
    area_ratio: Measured<T>,
    ambient_pressure_ratio: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::thrust_coefficient(
            area_ratio.value(),
            ambient_pressure_ratio.value(),
            k.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[area_ratio, ambient_pressure_ratio, k]: &[f64; 3]| {
            crate::nozzle::thrust_coefficient(*area_ratio, *ambient_pressure_ratio, *k)
                .ok()
                .map(|r| [r])
        },
        &["area_ratio", "ambient_pressure_ratio", "k"],
        &[
            area_ratio.value().to_f64(),
            ambient_pressure_ratio.value().to_f64(),
            k.value().to_f64(),
        ],
        &[
            area_ratio.std_dev().to_f64(),
            ambient_pressure_ratio.std_dev().to_f64(),
            k.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`characteristic_velocity`](crate::nozzle::characteristic_velocity) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::characteristic_velocity_u(m(3000.0, 3.0), m(1.2, 0.0012), m(400.0, 0.4)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#characteristic_velocity_u`.
pub fn characteristic_velocity_u<T: Float>(
    t0: Measured<T>,
    k: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::characteristic_velocity(t0.value(), k.value(), r.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[t0, k, r]: &[f64; 3]| {
            crate::nozzle::characteristic_velocity(*t0, *k, *r)
                .ok()
                .map(|r| [r])
        },
        &["t0", "k", "r"],
        &[t0.value().to_f64(), k.value().to_f64(), r.value().to_f64()],
        &[
            t0.std_dev().to_f64(),
            k.std_dev().to_f64(),
            r.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`specific_impulse`](crate::nozzle::specific_impulse) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::specific_impulse_u(m(1.5, 0.0015), m(1500.0, 1.5)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#specific_impulse_u`.
pub fn specific_impulse_u<T: Float>(
    thrust_coefficient: Measured<T>,
    characteristic_velocity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::nozzle::specific_impulse(
            thrust_coefficient.value(),
            characteristic_velocity.value(),
        )?;
        [r]
    };

    let inputs = [thrust_coefficient, characteristic_velocity];
    let [thrust_coefficient, characteristic_velocity] = inputs.map(|m| m.value().to_f64());
    Ok(crate::uncertain::finish(
        plain_result[0],
        [
            characteristic_velocity / (196_133.0 / 20_000.0),
            thrust_coefficient / (196_133.0 / 20_000.0),
        ],
        inputs.map(|m| m.value()),
        inputs.map(|m| m.std_dev()),
        None,
        ["thrust_coefficient", "characteristic_velocity"],
        [None, Some((0.0, true))],
    )?
    .output)
}

/// [`isothermal_choke_pressure_ratio`](crate::pipe_flow::isothermal_choke_pressure_ratio) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isothermal_choke_pressure_ratio_u(m(2.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_choke_pressure_ratio_u`.
pub fn isothermal_choke_pressure_ratio_u<T: Float>(
    loss: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::isothermal_choke_pressure_ratio(loss.value())?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[loss]: &[f64; 1]| {
            crate::pipe_flow::isothermal_choke_pressure_ratio(*loss)
                .ok()
                .map(|r| [r])
        },
        &["loss"],
        &[loss.value().to_f64()],
        &[loss.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`isothermal_outlet_pressure`](crate::pipe_flow::isothermal_outlet_pressure) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isothermal_outlet_pressure_u(m(500_000.0, 500.0), m(117.12, 0.117_12), m(300.0, 0.3), m(287.05, 0.287_05), m(0.02, 0.000_02), m(100.0, 0.1), m(0.05, 0.000_05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_outlet_pressure_u`.
pub fn isothermal_outlet_pressure_u<T: Float>(
    p1: Measured<T>,
    mass_flux: Measured<T>,
    temperature: Measured<T>,
    gas_constant: Measured<T>,
    friction_factor: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::isothermal_outlet_pressure(
            p1.value(),
            mass_flux.value(),
            temperature.value(),
            gas_constant.value(),
            friction_factor.value(),
            length.value(),
            diameter.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[
            p1,
            mass_flux,
            temperature,
            gas_constant,
            friction_factor,
            length,
            diameter,
        ]: &[f64; 7]| {
            crate::pipe_flow::isothermal_outlet_pressure(
                *p1,
                *mass_flux,
                *temperature,
                *gas_constant,
                *friction_factor,
                *length,
                *diameter,
            )
            .ok()
            .map(|r| [r])
        },
        &[
            "p1",
            "mass_flux",
            "temperature",
            "gas_constant",
            "friction_factor",
            "length",
            "diameter",
        ],
        &[
            p1.value().to_f64(),
            mass_flux.value().to_f64(),
            temperature.value().to_f64(),
            gas_constant.value().to_f64(),
            friction_factor.value().to_f64(),
            length.value().to_f64(),
            diameter.value().to_f64(),
        ],
        &[
            p1.std_dev().to_f64(),
            mass_flux.std_dev().to_f64(),
            temperature.std_dev().to_f64(),
            gas_constant.std_dev().to_f64(),
            friction_factor.std_dev().to_f64(),
            length.std_dev().to_f64(),
            diameter.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`isothermal_inlet_pressure`](crate::pipe_flow::isothermal_inlet_pressure) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isothermal_inlet_pressure_u(m(450_000.0, 450.0), m(117.12, 0.117_12), m(300.0, 0.3), m(287.05, 0.287_05), m(0.02, 0.000_02), m(100.0, 0.1), m(0.05, 0.000_05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_inlet_pressure_u`.
pub fn isothermal_inlet_pressure_u<T: Float>(
    p2: Measured<T>,
    mass_flux: Measured<T>,
    temperature: Measured<T>,
    gas_constant: Measured<T>,
    friction_factor: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::isothermal_inlet_pressure(
            p2.value(),
            mass_flux.value(),
            temperature.value(),
            gas_constant.value(),
            friction_factor.value(),
            length.value(),
            diameter.value(),
        )?;
        [r]
    };

    let (spread, warning) = std_devs(
        |[
            p2,
            mass_flux,
            temperature,
            gas_constant,
            friction_factor,
            length,
            diameter,
        ]: &[f64; 7]| {
            crate::pipe_flow::isothermal_inlet_pressure(
                *p2,
                *mass_flux,
                *temperature,
                *gas_constant,
                *friction_factor,
                *length,
                *diameter,
            )
            .ok()
            .map(|r| [r])
        },
        &[
            "p2",
            "mass_flux",
            "temperature",
            "gas_constant",
            "friction_factor",
            "length",
            "diameter",
        ],
        &[
            p2.value().to_f64(),
            mass_flux.value().to_f64(),
            temperature.value().to_f64(),
            gas_constant.value().to_f64(),
            friction_factor.value().to_f64(),
            length.value().to_f64(),
            diameter.value().to_f64(),
        ],
        &[
            p2.std_dev().to_f64(),
            mass_flux.std_dev().to_f64(),
            temperature.std_dev().to_f64(),
            gas_constant.std_dev().to_f64(),
            friction_factor.std_dev().to_f64(),
            length.std_dev().to_f64(),
            diameter.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result[0],
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`volumetric_flow_at_reference`](crate::pipe_flow::volumetric_flow_at_reference) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::volumetric_flow_at_reference_u(m(1.0, 0.001), m(287.05, 0.287_05), m(101_325.0, 101.325), m(273.15, 0.273_15)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#volumetric_flow_at_reference_u`.
pub fn volumetric_flow_at_reference_u<T: Float>(
    mass_flow: Measured<T>,
    gas_constant: Measured<T>,
    reference_pressure: Measured<T>,
    reference_temperature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::volumetric_flow_at_reference(
            mass_flow.value(),
            gas_constant.value(),
            reference_pressure.value(),
            reference_temperature.value(),
        )?;
        [r]
    };

    let inputs = [
        mass_flow,
        gas_constant,
        reference_pressure,
        reference_temperature,
    ];
    let [
        mass_flow,
        gas_constant,
        reference_pressure,
        reference_temperature,
    ] = inputs.map(|m| m.value().to_f64());
    Ok(crate::uncertain::finish(
        plain_result[0],
        [
            gas_constant * reference_temperature / reference_pressure,
            mass_flow * reference_temperature / reference_pressure,
            -mass_flow * gas_constant * reference_temperature
                / (reference_pressure * reference_pressure),
            mass_flow * gas_constant / reference_pressure,
        ],
        inputs.map(|m| m.value()),
        inputs.map(|m| m.std_dev()),
        None,
        [
            "mass_flow",
            "gas_constant",
            "reference_pressure",
            "reference_temperature",
        ],
        [
            Some((0.0, false)),
            Some((0.0, true)),
            Some((0.0, true)),
            Some((0.0, true)),
        ],
    )?
    .output)
}

/// [`isothermal_mass_flux`](crate::pipe_flow::isothermal_mass_flux) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::isothermal_mass_flux_u(m(500_000.0, 500.0), m(450_000.0, 450.0), m(300.0, 0.3), m(287.05, 0.287_05), m(0.02, 0.000_02), m(100.0, 0.1), m(0.05, 0.000_05)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#isothermal_mass_flux_u`.
pub fn isothermal_mass_flux_u<T: Float>(
    p1: Measured<T>,
    p2: Measured<T>,
    temperature: Measured<T>,
    gas_constant: Measured<T>,
    friction_factor: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::isothermal_mass_flux(
            p1.value(),
            p2.value(),
            temperature.value(),
            gas_constant.value(),
            friction_factor.value(),
            length.value(),
            diameter.value(),
        )?;
        [r.mass_flux, r.outlet_pressure]
    };

    let (spread, warning) = std_devs(
        |[
            p1,
            p2,
            temperature,
            gas_constant,
            friction_factor,
            length,
            diameter,
        ]: &[f64; 7]| {
            crate::pipe_flow::isothermal_mass_flux(
                *p1,
                *p2,
                *temperature,
                *gas_constant,
                *friction_factor,
                *length,
                *diameter,
            )
            .ok()
            .map(|r| [r.mass_flux, r.outlet_pressure])
        },
        &[
            "p1",
            "p2",
            "temperature",
            "gas_constant",
            "friction_factor",
            "length",
            "diameter",
        ],
        &[
            p1.value().to_f64(),
            p2.value().to_f64(),
            temperature.value().to_f64(),
            gas_constant.value().to_f64(),
            friction_factor.value().to_f64(),
            length.value().to_f64(),
            diameter.value().to_f64(),
        ],
        &[
            p1.std_dev().to_f64(),
            p2.std_dev().to_f64(),
            temperature.std_dev().to_f64(),
            gas_constant.std_dev().to_f64(),
            friction_factor.std_dev().to_f64(),
            length.std_dev().to_f64(),
            diameter.std_dev().to_f64(),
        ],
    )?;
    let mut out = plain_result.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning,
    });
    for (o, d) in out.iter_mut().zip(spread) {
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`adiabatic_mass_flux`](crate::pipe_flow::adiabatic_mass_flux) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_fluid_compressible::uncertain_rest::adiabatic_mass_flux_u(m(1.4, 0.0014), m(300_000.0, 300.0), m(300.0, 0.3), m(250_000.0, 250.0), m(287.05, 0.287_05), m(16.0, 0.016)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#adiabatic_mass_flux_u`.
pub fn adiabatic_mass_flux_u<T: Float>(
    gamma: Measured<T>,
    p1: Measured<T>,
    t1: Measured<T>,
    p2: Measured<T>,
    gas_constant: Measured<T>,
    loss: Measured<T>,
) -> Result<[Uncertain<T>; 5], UncertainError> {
    let plain_result = {
        let r = crate::pipe_flow::adiabatic_mass_flux(
            gamma.value(),
            p1.value(),
            t1.value(),
            p2.value(),
            gas_constant.value(),
            loss.value(),
        )?;
        [
            r.mass_flux,
            r.mach1,
            r.mach2,
            r.temperature2,
            r.outlet_pressure,
        ]
    };

    let (spread, warning) = std_devs(
        |[gamma, p1, t1, p2, gas_constant, loss]: &[f64; 6]| {
            crate::pipe_flow::adiabatic_mass_flux(*gamma, *p1, *t1, *p2, *gas_constant, *loss)
                .ok()
                .map(|r| {
                    [
                        r.mass_flux,
                        r.mach1,
                        r.mach2,
                        r.temperature2,
                        r.outlet_pressure,
                    ]
                })
        },
        &["gamma", "p1", "t1", "p2", "gas_constant", "loss"],
        &[
            gamma.value().to_f64(),
            p1.value().to_f64(),
            t1.value().to_f64(),
            p2.value().to_f64(),
            gas_constant.value().to_f64(),
            loss.value().to_f64(),
        ],
        &[
            gamma.std_dev().to_f64(),
            p1.std_dev().to_f64(),
            t1.std_dev().to_f64(),
            p2.std_dev().to_f64(),
            gas_constant.std_dev().to_f64(),
            loss.std_dev().to_f64(),
        ],
    )?;
    let mut out = plain_result.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning,
    });
    for (o, d) in out.iter_mut().zip(spread) {
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}
