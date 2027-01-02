//! Independent standard-deviation rows for the state-valued functions omitted in recheck 4.

use ricemath_fluid_compressible::*;

pub(super) fn call<T: Float>(name: &str, a: &[T]) -> Result<T, String> {
    let count = a.len() / 2;
    if name.starts_with("uncertain_area_") {
        let regime = if name.ends_with("super") {
            Regime::Supersonic
        } else {
            Regime::Subsonic
        };
        return isentropic_mach_from_area_ratio_propagate([a[0], a[1]], [a[2], a[3]], None, regime)
            .map(|q| q.output.std_dev)
            .map_err(|e| format!("{e:?}"));
    }
    let v3: [T; 3] = core::array::from_fn(|i| a[i]);
    let s3: [T; 3] = core::array::from_fn(|i| a[i + count]);
    if name.starts_with("uncertain_wave_") {
        let branch = if name.ends_with("strong") {
            ShockBranch::Strong
        } else {
            ShockBranch::Weak
        };
        return oblique_shock_wave_angle_propagate(v3, s3, None, branch)
            .map(|q| q.output.std_dev)
            .map_err(|e| format!("{e:?}"));
    }
    if name.starts_with("uncertain_reflection_") {
        let q = oblique_shock_regular_reflection_propagate(v3, s3, None, ShockBranch::Weak)
            .map_err(|e| format!("{e:?}"))?;
        return Ok(match name {
            "uncertain_reflection_0" => q.deflection.output.std_dev,
            "uncertain_reflection_1" => q.intermediate_mach.output.std_dev,
            "uncertain_reflection_2" => q.reflected_wave_angle.output.std_dev,
            "uncertain_reflection_3" => q.wall_angle.output.std_dev,
            "uncertain_reflection_4" => q.downstream_mach.output.std_dev,
            _ => q.pressure_ratio.output.std_dev,
        });
    }
    if name.starts_with("uncertain_polar_") {
        return match name {
            "uncertain_polar_0" | "uncertain_polar_1" => {
                shock_polar_velocity_propagate(v3, s3, None).map(|q| {
                    if name.ends_with('0') {
                        q.u.output.std_dev
                    } else {
                        q.v.output.std_dev
                    }
                })
            }
            _ => shock_polar_pressure_propagate(v3, s3, None).map(|q| {
                if name.ends_with('2') {
                    q.deflection.output.std_dev
                } else {
                    q.pressure_ratio.output.std_dev
                }
            }),
        }
        .map_err(|e| format!("{e:?}"));
    }
    let v4: [T; 4] = core::array::from_fn(|i| a[i]);
    let s4: [T; 4] = core::array::from_fn(|i| a[i + count]);
    match name {
        "uncertain_vibration_iso_0" => {
            vibrational_isentropic_mach_propagate(v4, s4, None).map(|q| q.output.std_dev)
        }
        "uncertain_vibration_iso_1" => {
            vibrational_isentropic_pressure_ratio_propagate(v4, s4, None).map(|q| q.output.std_dev)
        }
        _ => vibrational_normal_shock_propagate(v4, s4, None).map(|q| match name {
            "uncertain_vibration_0" => q.pressure_ratio.output.std_dev,
            "uncertain_vibration_1" => q.density_ratio.output.std_dev,
            _ => q.temperature_ratio.output.std_dev,
        }),
    }
    .map_err(|e| format!("{e:?}"))
}
