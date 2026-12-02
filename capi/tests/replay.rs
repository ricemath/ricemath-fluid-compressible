//! Bit-for-bit C ABI parity with the core on every fixture input.
#[cfg(test)]
mod tests {
    use ricemath_fluid_compressible::{self as math, Error, Float, Regime, ShockBranch};
    use ricemath_fluid_compressible_capi::{self as c};
    use std::collections::BTreeMap;

    fn expected_code(error: &Error, arguments: &[&str]) -> i32 {
        let (kind, name) = match error {
            Error::InvalidInput { name, .. } => (1, *name),
            Error::NoValue { .. } => (2, ""),
            Error::NoConvergence { .. } => (3, ""),
            _ => (6, ""),
        };
        let position = arguments
            .iter()
            .position(|&argument| argument == name)
            .map_or(0, |position| 256 * (i32::try_from(position).unwrap() + 1));
        kind + position
    }

    const ZERO: c::RmCompErrorDetail = c::RmCompErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    fn dirty() -> c::RmCompErrorDetail {
        c::RmCompErrorDetail {
            code: -1,
            set: 31,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    // Each entry supplies the core path, both exports, and one argument pattern.
    // Branch conversion is independent of the C ABI conversion helpers.
    macro_rules! replay {
($( $module:ident::$core:ident, $double:ident, $single:ident $names:tt ($($i:literal),+) $(; $branch:ident)? ),+ $(,)?) => {
    replay!(@run replay_f64, f64, "values.tsv", include_str!("../../tests/fixtures/values.tsv"), 6653;
        $( $module::$core, $double $names ($($i),+) $(; $branch)? ),+);
    replay!(@run replay_f32, f32, "values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), 6609;
        $( $module::$core, $single $names ($($i),+) $(; $branch)? ),+);
};
(@branch $b:expr, regime) => {
    match $b { "subsonic" => Regime::Subsonic, "supersonic" => Regime::Supersonic, _ => panic!("invalid regime") }
};
(@branch $b:expr, shock) => {
    match $b { "weak" => ShockBranch::Weak, "strong" => ShockBranch::Strong, _ => panic!("invalid shock branch") }
};
(@run $test:ident, $float:ty, $file:literal, $text:expr, $expected:literal;
    $( $module:ident::$core:ident, $export:ident $names:tt ($($i:literal),+) $(; $branch:ident)? ),+) => {
    #[test]
    fn $test() {
        let mut lines = $text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split_whitespace().collect();
        let col = |name| columns.iter().position(|&c| c == name).unwrap();
        let mut counts = BTreeMap::from([$( (stringify!($core), 0_usize) ),+]);
        assert_eq!(counts.len(), 50);
        let mut failures = Vec::new();
        let (mut rows, mut errors) = (0, 0);
        for line in lines {
            rows += 1;
            let fields: Vec<_> = line.split_whitespace().collect();
            assert_eq!(fields.len(), columns.len());
            let function = fields[col("function")];
            let branch = fields[col("branch")];
            let code = match branch {
                "subsonic" | "weak" | "-" => 0,
                "supersonic" | "strong" => 1,
                _ => panic!("invalid branch {branch}"),
            };
            let args: Vec<$float> = ["gamma", "a1", "a2"].iter()
                .map(|&name| fields[col(name)]).filter(|&field| field != "-")
                .map(|field| <$float as Float>::from_f64(field.parse::<f64>().unwrap())).collect();
            let context = format!("{}: {function} gamma={} branch={branch} a1={} a2={}",
                $file, fields[col("gamma")], fields[col("a1")], fields[col("a2")]);
            let mut out: $float = -123.25;
            let marker = out.to_bits();
            let mut detail = dirty();
            let (expected, status, null_status, arguments) = match function {
                $( stringify!($core) => {
                    let expected = math::$module::$core($(args[$i],)+ $(replay!(@branch branch, $branch))?);
                    // SAFETY: out and detail are aligned, writable, exclusive and distinct.
                    let status = unsafe { c::$export($(args[$i],)+ $( { let _ = stringify!($branch); code },)? &raw mut out, &raw mut detail) };
                    let first_bits = out.to_bits();
                    out = -123.25;
                    // SAFETY: out is valid exclusive storage; null detail is supported.
                    let null_status = unsafe { c::$export($(args[$i],)+ $( { let _ = stringify!($branch); code },)? &raw mut out, core::ptr::null_mut()) };
                    assert_eq!(out.to_bits(), first_bits, "{context}: null detail output");
                    (expected, status, null_status, &$names[..])
                }, )+
                _ => { failures.push(format!("{context}: unknown function")); continue; }
            };
            assert_eq!(null_status, status, "{context}: null detail status");
            let expected_detail = match &expected {
                Ok(_) => ZERO,
                Err(error) => c::fault_of(error, arguments).detail(),
            };
            assert_eq!(detail, expected_detail, "{context}: detail");
            *counts.get_mut(function).unwrap() += 1;
            let equal = match expected {
                Ok(value) => status == 0 && out.to_bits() == value.to_bits(),
                Err(error) => {
                    errors += 1;
                    status == expected_code(&error, arguments) && out.to_bits() == marker
                }
            };
            if !equal {
                failures.push(format!("{context}: core={expected:?}, C status={status}, out={out:?}"));
            }
        }
        println!("{}: {rows} rows, {errors} error rows", $file);
        assert_eq!(rows, $expected);
        assert!(counts.values().all(|&count| count > 0), "missing function rows: {counts:?}");
        assert!(errors >= 1000);
        assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    }
};
}

    replay! {
        isentropic::isentropic_temperature_ratio, rm_comp_isentropic_temperature_ratio, rm_comp_isentropic_temperature_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        isentropic::isentropic_pressure_ratio, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        isentropic::isentropic_density_ratio, rm_comp_isentropic_density_ratio, rm_comp_isentropic_density_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        isentropic::isentropic_area_ratio, rm_comp_isentropic_area_ratio, rm_comp_isentropic_area_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        isentropic_inverse::isentropic_mach_from_temperature_ratio, rm_comp_isentropic_mach_from_temperature_ratio, rm_comp_isentropic_mach_from_temperature_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        isentropic_inverse::isentropic_mach_from_pressure_ratio, rm_comp_isentropic_mach_from_pressure_ratio, rm_comp_isentropic_mach_from_pressure_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        isentropic_inverse::isentropic_mach_from_density_ratio, rm_comp_isentropic_mach_from_density_ratio, rm_comp_isentropic_mach_from_density_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        isentropic_inverse::isentropic_mach_from_area_ratio, rm_comp_isentropic_mach_from_area_ratio, rm_comp_isentropic_mach_from_area_ratio_f32 ["gamma", "ratio", "regime", "out"] (0, 1); regime,
        normal_shock::normal_shock_mach, rm_comp_normal_shock_mach, rm_comp_normal_shock_mach_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock::normal_shock_pressure_ratio, rm_comp_normal_shock_pressure_ratio, rm_comp_normal_shock_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock::normal_shock_density_ratio, rm_comp_normal_shock_density_ratio, rm_comp_normal_shock_density_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock::normal_shock_temperature_ratio, rm_comp_normal_shock_temperature_ratio, rm_comp_normal_shock_temperature_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock::normal_shock_total_pressure_ratio, rm_comp_normal_shock_total_pressure_ratio, rm_comp_normal_shock_total_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock::normal_shock_pitot_ratio, rm_comp_normal_shock_pitot_ratio, rm_comp_normal_shock_pitot_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        normal_shock_inverse::normal_shock_mach_from_pressure_ratio, rm_comp_normal_shock_mach_from_pressure_ratio, rm_comp_normal_shock_mach_from_pressure_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        normal_shock_inverse::normal_shock_mach_from_density_ratio, rm_comp_normal_shock_mach_from_density_ratio, rm_comp_normal_shock_mach_from_density_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        normal_shock_inverse::normal_shock_mach_from_temperature_ratio, rm_comp_normal_shock_mach_from_temperature_ratio, rm_comp_normal_shock_mach_from_temperature_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio, rm_comp_normal_shock_mach_from_total_pressure_ratio, rm_comp_normal_shock_mach_from_total_pressure_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        normal_shock_inverse::normal_shock_mach_from_downstream_mach, rm_comp_normal_shock_mach_from_downstream_mach, rm_comp_normal_shock_mach_from_downstream_mach_f32 ["gamma", "mach2", "out"] (0, 1),
        oblique::oblique_shock_deflection, rm_comp_oblique_shock_deflection, rm_comp_oblique_shock_deflection_f32 ["gamma", "mach", "beta", "out"] (0, 1, 2),
        oblique::oblique_shock_downstream_mach, rm_comp_oblique_shock_downstream_mach, rm_comp_oblique_shock_downstream_mach_f32 ["gamma", "mach", "beta", "out"] (0, 1, 2),
        oblique::oblique_shock_max_deflection, rm_comp_oblique_shock_max_deflection, rm_comp_oblique_shock_max_deflection_f32 ["gamma", "mach", "out"] (0, 1),
        oblique::oblique_shock_max_deflection_wave_angle, rm_comp_oblique_shock_max_deflection_wave_angle, rm_comp_oblique_shock_max_deflection_wave_angle_f32 ["gamma", "mach", "out"] (0, 1),
        oblique::oblique_shock_sonic_wave_angle, rm_comp_oblique_shock_sonic_wave_angle, rm_comp_oblique_shock_sonic_wave_angle_f32 ["gamma", "mach", "out"] (0, 1),
        oblique::oblique_shock_sonic_deflection, rm_comp_oblique_shock_sonic_deflection, rm_comp_oblique_shock_sonic_deflection_f32 ["gamma", "mach", "out"] (0, 1),
        oblique_wave::oblique_shock_wave_angle, rm_comp_oblique_shock_wave_angle, rm_comp_oblique_shock_wave_angle_f32 ["gamma", "mach", "theta", "branch", "out"] (0, 1, 2); shock,
        prandtl_meyer::prandtl_meyer_angle, rm_comp_prandtl_meyer_angle, rm_comp_prandtl_meyer_angle_f32 ["gamma", "mach", "out"] (0, 1),
        prandtl_meyer::prandtl_meyer_max_angle, rm_comp_prandtl_meyer_max_angle, rm_comp_prandtl_meyer_max_angle_f32 ["gamma", "out"] (0),
        prandtl_meyer::prandtl_meyer_mach, rm_comp_prandtl_meyer_mach, rm_comp_prandtl_meyer_mach_f32 ["gamma", "nu", "out"] (0, 1),
        prandtl_meyer::expansion_fan_mach, rm_comp_expansion_fan_mach, rm_comp_expansion_fan_mach_f32 ["gamma", "mach", "turn", "out"] (0, 1, 2),
        prandtl_meyer::mach_angle, rm_comp_mach_angle, rm_comp_mach_angle_f32 ["mach", "out"] (0),
        fanno::fanno_temperature_ratio, rm_comp_fanno_temperature_ratio, rm_comp_fanno_temperature_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        fanno::fanno_pressure_ratio, rm_comp_fanno_pressure_ratio, rm_comp_fanno_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        fanno::fanno_density_ratio, rm_comp_fanno_density_ratio, rm_comp_fanno_density_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        fanno::fanno_velocity_ratio, rm_comp_fanno_velocity_ratio, rm_comp_fanno_velocity_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        fanno::fanno_total_pressure_ratio, rm_comp_fanno_total_pressure_ratio, rm_comp_fanno_total_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        fanno::fanno_friction_parameter, rm_comp_fanno_friction_parameter, rm_comp_fanno_friction_parameter_f32 ["gamma", "mach", "out"] (0, 1),
        fanno_inverse::fanno_mach_from_temperature_ratio, rm_comp_fanno_mach_from_temperature_ratio, rm_comp_fanno_mach_from_temperature_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        fanno_inverse::fanno_mach_from_pressure_ratio, rm_comp_fanno_mach_from_pressure_ratio, rm_comp_fanno_mach_from_pressure_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        fanno_inverse::fanno_mach_from_friction_parameter, rm_comp_fanno_mach_from_friction_parameter, rm_comp_fanno_mach_from_friction_parameter_f32 ["gamma", "value", "regime", "out"] (0, 1); regime,
        fanno_inverse::fanno_mach_from_total_pressure_ratio, rm_comp_fanno_mach_from_total_pressure_ratio, rm_comp_fanno_mach_from_total_pressure_ratio_f32 ["gamma", "ratio", "regime", "out"] (0, 1); regime,
        rayleigh::rayleigh_pressure_ratio, rm_comp_rayleigh_pressure_ratio, rm_comp_rayleigh_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh::rayleigh_temperature_ratio, rm_comp_rayleigh_temperature_ratio, rm_comp_rayleigh_temperature_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh::rayleigh_density_ratio, rm_comp_rayleigh_density_ratio, rm_comp_rayleigh_density_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh::rayleigh_velocity_ratio, rm_comp_rayleigh_velocity_ratio, rm_comp_rayleigh_velocity_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh::rayleigh_total_temperature_ratio, rm_comp_rayleigh_total_temperature_ratio, rm_comp_rayleigh_total_temperature_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh::rayleigh_total_pressure_ratio, rm_comp_rayleigh_total_pressure_ratio, rm_comp_rayleigh_total_pressure_ratio_f32 ["gamma", "mach", "out"] (0, 1),
        rayleigh_inverse::rayleigh_mach_from_pressure_ratio, rm_comp_rayleigh_mach_from_pressure_ratio, rm_comp_rayleigh_mach_from_pressure_ratio_f32 ["gamma", "ratio", "out"] (0, 1),
        rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio, rm_comp_rayleigh_mach_from_total_temperature_ratio, rm_comp_rayleigh_mach_from_total_temperature_ratio_f32 ["gamma", "ratio", "regime", "out"] (0, 1); regime,
        rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio, rm_comp_rayleigh_mach_from_total_pressure_ratio, rm_comp_rayleigh_mach_from_total_pressure_ratio_f32 ["gamma", "ratio", "regime", "out"] (0, 1); regime,
    }
}
