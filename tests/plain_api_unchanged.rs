//! Plain API compatibility snapshot (not an independent mathematical oracle).
//! Regenerate explicitly: `python3 tools/oracle/gen_plain_api.py`
//! Tests only read `tests/data/plain_api.txt`; the generator owns all writes.

use ricemath_fluid_compressible::*;
use ricemath_fluid_compressible::{
    compression::*, conical::*, nozzle::*, pipe_flow::*, pipeline::*, reflection::*,
    shock_polar::*, vibrational::*,
};
use std::{collections::BTreeMap, fs, io::Write, path::Path};

type Rows = BTreeMap<String, String>;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn signatures() -> Rows {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut rows = Rows::new();
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        if path.ends_with("uncertain.rs")
            || path.ends_with("uncertain_shock.rs")
            || path.ends_with("uncertain_wave.rs")
            || path.ends_with("uncertain_conical.rs")
            || path.ends_with("uncertain_part4.rs")
        {
            // The uncertain types are new API, not a plain signature.
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let clean = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for tail in clean.split("pub fn ").skip(1) {
            let signature = tail.split('{').next().unwrap();
            if signature.starts_with('$') {
                continue;
            }
            let name = signature.split(['<', '(']).next().unwrap();
            rows.insert(format!("rust:{name}"), compact(signature));
        }
        if path.ends_with("float.rs") {
            let trait_text = clean
                .split("pub trait Float:")
                .nth(1)
                .unwrap()
                .split("#[inline]")
                .next()
                .unwrap();
            for tail in trait_text.split("    fn ").skip(1) {
                let signature = tail.split(';').next().unwrap();
                let name = signature.split('(').next().unwrap();
                rows.insert(format!("rust:Float::{name}"), compact(signature));
            }
        }
        if path.ends_with("batch.rs") {
            let template = clean
                .split("pub fn $batch")
                .nth(1)
                .unwrap()
                .split('{')
                .next()
                .unwrap();
            for tail in clean.split("batch_relation!(").skip(1) {
                let name = tail.trim().split(',').next().unwrap();
                rows.insert(
                    format!("rust:{name}"),
                    compact(&format!("{name}{template}")),
                );
            }
        }
    }
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_fluid_compressible.h")).unwrap();
    // Prototypes are delimited by semicolons; retain the return type as well.
    for part in header.split(';') {
        if let Some(open) = part.rfind('(') {
            let prefix = part.get(..open).unwrap();
            if let Some(start) = prefix.rfind("rm_comp_") {
                let name = prefix.get(start..).unwrap().trim();
                if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    let declaration = part
                        .lines()
                        .skip_while(|l| !l.contains(name))
                        .collect::<Vec<_>>()
                        .join(" ");
                    rows.insert(format!("c:{name}"), compact(&declaration));
                }
            }
        }
    }
    rows
}

macro_rules! pin {
    ($rows:ident, $name:ident, $point:literal, $v:ident, ($($arg:expr),*), [$($field:expr),*]) => {{
        let $v = $name::<f64>($($arg),*).unwrap_or_else(|e| panic!("{} point {}: {e}", stringify!($name), $point));
        $rows.insert(format!("bits:{}:f64:{}", stringify!($name), $point),
            [$($field.to_bits().to_string()),*].join(","));
        let $v = $name::<f32>($($arg),*).unwrap_or_else(|e| panic!("{} point {}: {e}", stringify!($name), $point));
        $rows.insert(format!("bits:{}:f32:{}", stringify!($name), $point),
            [$($field.to_bits().to_string()),*].join(","));
    }};
}

macro_rules! pin_points {
    ($rows:ident, $v:ident, [$a:tt, $b:tt, $c:tt], {$($name:ident => $fields:tt),+ $(,)?}) => {
        $(
            pin!($rows, $name, 0, $v, $a, $fields);
            pin!($rows, $name, 1, $v, $b, $fields);
            pin!($rows, $name, 2, $v, $c, $fields);
        )+
    };
}

fn scalar_rows() -> Rows {
    let mut rows = Rows::new();
    scalar_group_0(&mut rows);
    scalar_group_1(&mut rows);
    scalar_group_2(&mut rows);
    scalar_group_3(&mut rows);
    pipeline_rows::<f64>(&mut rows, "f64");
    pipeline_rows::<f32>(&mut rows, "f32");
    rows
}

// Names of the C header that are not plain Rust functions of their own (the pins of the Rust function
// cover the same code): error_kind, error_kind_name, status_name and version are C-only helpers;
// nozzle_mass_flow, nozzle_choked_mass_flow, nozzle_choked_flow_parameter, nozzle_mass_flow_parameter,
// nozzle_critical_pressure_ratio, nozzle_discharge_mass_flow, nozzle_throat_area_for_mass_flow,
// nozzle_thrust, nozzle_thrust_coefficient, nozzle_characteristic_velocity and nozzle_specific_impulse
// are the C names of the nozzle functions with the same ending; exact is `PipelineStdDev::exact`, which
// gives zeros; batch_kernel gives the name of a kernel, not a number.

fn scalar_group_0(rows: &mut Rows) {
    pin_points!(rows, v, [(1.3, 2.0, 0.7), (1.4, 2.5, 0.8), (1.6, 3.0, 0.9)], {
        conical_shock_flow_taylor_maccoll => [v.cone_angle, v.surface_mach, v.surface_pressure_ratio],
        oblique_shock_deflection => [v],
        oblique_shock_downstream_mach => [v],
        shock_polar_velocity => [v.0, v.1],
        shock_polar_pressure => [v.0, v.1],
    });
    pin_points!(rows, v, [(1.3, 2.0), (1.4, 2.5), (1.6, 3.0)], {
        conical_shock_max_cone_angle_taylor_maccoll => [v],
        fanno_temperature_ratio => [v],
        fanno_pressure_ratio => [v],
        fanno_density_ratio => [v],
        fanno_velocity_ratio => [v],
        fanno_total_pressure_ratio => [v],
        fanno_friction_parameter => [v],
        isentropic_temperature_ratio => [v],
        isentropic_pressure_ratio => [v],
        isentropic_density_ratio => [v],
        isentropic_area_ratio => [v],
        normal_shock_mach => [v],
        normal_shock_pressure_ratio => [v],
        normal_shock_density_ratio => [v],
        normal_shock_temperature_ratio => [v],
        normal_shock_total_pressure_ratio => [v],
        normal_shock_pitot_ratio => [v],
        oblique_shock_max_deflection => [v],
        oblique_shock_max_deflection_wave_angle => [v],
        oblique_shock_sonic_wave_angle => [v],
        oblique_shock_sonic_deflection => [v],
        prandtl_meyer_angle => [v],
        rayleigh_pressure_ratio => [v],
        rayleigh_temperature_ratio => [v],
        rayleigh_density_ratio => [v],
        rayleigh_velocity_ratio => [v],
        rayleigh_total_temperature_ratio => [v],
        rayleigh_total_pressure_ratio => [v],
        end_wall_reflected_shock_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 2.0, 0.15, ShockBranch::Weak), (1.4, 2.5, 0.2, ShockBranch::Strong), (1.6, 3.0, 0.25, ShockBranch::Weak)], {
        conical_shock_wave_angle_taylor_maccoll => [v],
    });
    pin_points!(rows, v, [(1.3, 0.05, Regime::Subsonic), (1.4, 0.1, Regime::Supersonic), (1.6, 0.15, Regime::Subsonic)], {
        fanno_mach_from_friction_parameter => [v],
    });
    pin_points!(rows, v, [(1.3, 1.1, Regime::Subsonic), (1.4, 1.2, Regime::Supersonic), (1.6, 1.3, Regime::Subsonic)], {
        fanno_mach_from_total_pressure_ratio => [v],
        isentropic_mach_from_area_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 0.8), (1.4, 0.9), (1.6, 1.0)], {
        fanno_mach_from_temperature_ratio => [v],
    });
}

fn scalar_group_1(rows: &mut Rows) {
    pin_points!(rows, v, [(1.3, 1.1), (1.4, 1.2), (1.6, 1.3)], {
        fanno_mach_from_pressure_ratio => [v],
        isentropic_mach_from_temperature_ratio => [v],
        isentropic_mach_from_pressure_ratio => [v],
        isentropic_mach_from_density_ratio => [v],
        normal_shock_mach_from_pressure_ratio => [v],
        normal_shock_mach_from_density_ratio => [v],
        normal_shock_mach_from_temperature_ratio => [v],
        rayleigh_mach_from_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 0.8), (1.4, 0.7), (1.6, 0.6)], {
        normal_shock_mach_from_downstream_mach => [v],
    });
    pin_points!(rows, v, [(1.3, 0.9), (1.4, 0.8), (1.6, 0.7)], {
        normal_shock_mach_from_total_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 2.0, 0.05, ShockBranch::Weak), (1.4, 2.5, 0.1, ShockBranch::Strong), (1.6, 3.0, 0.15, ShockBranch::Weak)], {
        oblique_shock_wave_angle => [v],
    });
    pin_points!(rows, v, [(1.3), (1.4), (1.6)], {
        prandtl_meyer_max_angle => [v],
    });
    pin_points!(rows, v, [(1.3, 0.1), (1.4, 0.2), (1.6, 0.3)], {
        prandtl_meyer_mach => [v],
    });
    pin_points!(rows, v, [(1.3, 2.0, 0.05), (1.4, 2.5, 0.1), (1.6, 3.0, 0.15)], {
        expansion_fan_mach => [v],
    });
    pin_points!(rows, v, [(2.0), (2.5), (3.0)], {
        mach_angle => [v],
    });
    pin_points!(rows, v, [(1.3, 0.9, Regime::Subsonic), (1.4, 0.8, Regime::Supersonic), (1.6, 0.7, Regime::Subsonic)], {
        rayleigh_mach_from_total_temperature_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 1.01, Regime::Subsonic), (1.4, 1.02, Regime::Supersonic), (1.6, 1.03, Regime::Subsonic)], {
        rayleigh_mach_from_total_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 2.0, 0.6, ShockBranch::Weak), (1.4, 2.5, 0.55, ShockBranch::Strong), (1.6, 3.0, 0.5, ShockBranch::Weak)], {
        oblique_shock_regular_reflection => [
            v.deflection,
            v.intermediate_mach,
            v.reflected_wave_angle,
            v.wall_angle,
            v.downstream_mach,
            v.pressure_ratio
        ],
    });
    pin_points!(rows, v, [(1.3, 3055.0, 500.0), (1.4, 3055.0, 800.0), (1.6, 3055.0, 1000.0)], {
        vibrational_gamma => [v],
    });
    pin_points!(rows, v, [(1.3, 3055.0, 2000.0, 500.0), (1.4, 3055.0, 2000.0, 800.0), (1.6, 3055.0, 2000.0, 1000.0)], {
        vibrational_isentropic_mach => [v],
        vibrational_isentropic_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.3, 3055.0, 2.0, 500.0), (1.4, 3055.0, 2.5, 800.0), (1.6, 3055.0, 3.0, 1000.0)], {
        vibrational_normal_shock => [v.pressure_ratio, v.density_ratio, v.temperature_ratio],
    });
}

fn scalar_group_2(rows: &mut Rows) {
    pin_points!(rows, v, [(1.0e5, 3.0e5, 300.0, 1.0), (2.0e5, 6.0e5, 320.0, 0.95), (1.5e5, 9.0e5, 350.0, 0.9)], {
        isothermal_work_compression => [v],
    });
    pin_points!(rows, v, [(300.0, 1.4, 1.0e5, 3.0e5, 1.0, 0.75), (320.0, 1.3, 2.0e5, 6.0e5, 0.95, 0.8), (350.0, 1.2, 1.5e5, 9.0e5, 0.9, 0.7)], {
        isentropic_work_compression => [v],
    });
    pin_points!(rows, v, [(300.0, 1.0e5, 3.0e5, 1.4, 0.75), (320.0, 2.0e5, 6.0e5, 1.3, 0.8), (350.0, 1.5e5, 9.0e5, 1.2, 0.7)], {
        isentropic_t_rise_compression => [v],
    });
    pin_points!(rows, v, [(1.4, 0.75), (1.3, 0.8), (1.2, 0.7)], {
        polytropic_exponent => [v],
    });
    pin_points!(rows, v, [(1.4, 1.5), (1.3, 1.4), (1.2, 1.3)], {
        polytropic_efficiency_from_exponent => [v],
    });
    pin_points!(rows, v, [(3.0, 1.4, 0.75), (5.0, 1.3, 0.8), (2.0, 1.2, 0.7)], {
        isentropic_efficiency_from_polytropic => [v],
        polytropic_efficiency_from_isentropic => [v],
    });
    pin_points!(rows, v, [(5000.0, 1.0), (6000.0, 2.0), (7000.0, 3.0)], {
        compression_power => [v],
    });
    pin_points!(rows, v, [(5000.0, 0.029, 1.0), (6000.0, 0.044, 2.0), (7000.0, 0.016, 3.0)], {
        compression_power_mass => [v],
    });
    pin_points!(rows, v, [(0.5, 1.4), (1.0, 1.3), (2.0, 1.2)], {
        mass_flow_parameter => [v],
    });
    pin_points!(rows, v, [(1.4), (1.3), (1.2)], {
        choked_flow_parameter => [v],
        critical_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(1.0, 0.5, 1.0e5, 300.0, 1.4, 287.0), (0.5, 1.0, 2.0e5, 350.0, 1.3, 300.0), (2.0, 0.8, 3.0e5, 400.0, 1.2, 320.0)], {
        mass_flow => [v],
    });
    pin_points!(rows, v, [(1.0, 1.0e5, 300.0, 1.4, 287.0), (0.5, 2.0e5, 350.0, 1.3, 300.0), (2.0, 3.0e5, 400.0, 1.2, 320.0)], {
        choked_mass_flow => [v],
    });
    pin_points!(rows, v, [(100.0, 1.0e5, 300.0, 1.4, 287.0), (50.0, 2.0e5, 350.0, 1.3, 300.0), (200.0, 3.0e5, 400.0, 1.2, 320.0)], {
        throat_area_for_mass_flow => [v],
    });
    pin_points!(rows, v, [(1.0, 1.0e5, 300.0, 5.0e4, 1.4, 287.0, 0.9), (0.5, 2.0e5, 350.0, 1.0e5, 1.3, 300.0, 0.95), (2.0, 3.0e5, 400.0, 1.5e5, 1.2, 320.0, 0.8)], {
        discharge_mass_flow => [v.0],
    });
}

fn scalar_group_3(rows: &mut Rows) {
    pin_points!(rows, v, [(2.0, 1.4), (3.0, 1.3), (4.0, 1.2)], {
        nozzle_pressure_ratios => [v.0, v.1, v.2],
    });
    pin_points!(rows, v, [(2.0, 0.85, 1.4), (2.0, 0.8, 1.4), (3.0, 0.9, 1.3)], {
        nozzle_shock_location => [v.0, v.1, v.2, v.3],
    });
    pin_points!(rows, v, [(2.0, 0.01, 1.4), (3.0, 0.02, 1.3), (4.0, 0.03, 1.2)], {
        thrust_coefficient => [v],
    });
    pin_points!(rows, v, [(1.0, 1.0e5, 1.5), (0.5, 2.0e5, 1.6), (2.0, 3.0e5, 1.7)], {
        thrust => [v],
    });
    pin_points!(rows, v, [(300.0, 1.4, 287.0), (350.0, 1.3, 300.0), (400.0, 1.2, 320.0)], {
        characteristic_velocity => [v],
    });
    pin_points!(rows, v, [(1.5, 1000.0), (1.6, 1500.0), (1.7, 2000.0)], {
        specific_impulse => [v],
    });
    pin_points!(rows, v, [(1.0), (2.0), (5.0)], {
        isothermal_choke_pressure_ratio => [v],
    });
    pin_points!(rows, v, [(5.0e5, 4.0e5, 300.0, 287.0, 0.02, 100.0, 0.1), (6.0e5, 5.0e5, 320.0, 300.0, 0.03, 200.0, 0.2), (7.0e5, 6.0e5, 350.0, 320.0, 0.01, 50.0, 0.3)], {
        isothermal_mass_flux => [v.mass_flux, v.outlet_pressure],
    });
    pin_points!(rows, v, [(5.0e5, 10.0, 300.0, 287.0, 0.02, 100.0, 0.1), (6.0e5, 20.0, 320.0, 300.0, 0.03, 200.0, 0.2), (7.0e5, 30.0, 350.0, 320.0, 0.01, 50.0, 0.3)], {
        isothermal_outlet_pressure => [v],
    });
    pin_points!(rows, v, [(4.0e5, 10.0, 300.0, 287.0, 0.02, 100.0, 0.1), (5.0e5, 20.0, 320.0, 300.0, 0.03, 200.0, 0.2), (6.0e5, 30.0, 350.0, 320.0, 0.01, 50.0, 0.3)], {
        isothermal_inlet_pressure => [v],
    });
    pin_points!(rows, v, [(1.4, 5.0e5, 300.0, 4.0e5, 287.0, 1.0), (1.3, 6.0e5, 320.0, 5.0e5, 300.0, 2.0), (1.2, 7.0e5, 350.0, 6.0e5, 320.0, 0.5)], {
        adiabatic_mass_flux => [v.mass_flux, v.mach1, v.mach2, v.temperature2],
    });
    pin_points!(rows, v, [(1.0, 287.0, 101_325.0, 288.15), (2.0, 300.0, 100_000.0, 273.15), (3.0, 320.0, 101_325.0, 293.15)], {
        volumetric_flow_at_reference => [v],
    });
    for (point, (area_ratio, back, k)) in [(2.0, 0.85, 1.4), (2.0, 0.5, 1.4), (3.0, 0.01, 1.3)]
        .into_iter()
        .enumerate()
    {
        let regime = nozzle_regime::<f64>(area_ratio, back, k).unwrap();
        rows.insert(
            format!("bits:nozzle_regime:f64:{point}"),
            format!("{regime:?}"),
        );
    }
}

/// The pipeline functions, for all eight formulas, at two inputs.
fn pipeline_rows<T: Float>(rows: &mut Rows, tag: &str) {
    for (point, (sg, t, l, d, p1, p2)) in [
        (0.6, 288.0, 1.0e5, 0.5, 5.0e6, 4.0e6),
        (0.7, 300.0, 5.0e4, 0.3, 4.0e6, 3.0e6),
    ]
    .into_iter()
    .enumerate()
    {
        let input = PipelineInput::<T>::new(
            T::from_f64(sg),
            T::from_f64(t),
            T::from_f64(l),
            T::from_f64(d),
            T::from_f64(p1),
            T::from_f64(p2),
        );
        let mut all = [T::ZERO; 8];
        pipeline_flow_all(&input, &mut all).unwrap();
        let bits = |x: T| format!("{:?}", x.to_f64().to_bits());
        rows.insert(
            format!("bits:pipeline_flow_all:{tag}:{point}"),
            all.iter().map(|x| bits(*x)).collect::<Vec<_>>().join(","),
        );
        for (i, f) in PIPELINE_FORMULAS.into_iter().enumerate() {
            let q = pipeline_flow(f, &input).unwrap();
            let key = |name: &str| format!("bits:{name}:{tag}:{point}:{i}");
            rows.insert(key("pipeline_flow"), bits(q));
            rows.insert(
                key("pipeline_inlet_pressure"),
                bits(pipeline_inlet_pressure(f, &input, q).unwrap()),
            );
            rows.insert(
                key("pipeline_outlet_pressure"),
                bits(pipeline_outlet_pressure(f, &input, q).unwrap()),
            );
            rows.insert(
                key("pipeline_length"),
                bits(pipeline_length(f, &input, q).unwrap()),
            );
            rows.insert(
                key("pipeline_diameter"),
                bits(pipeline_diameter(f, &input, q).unwrap()),
            );
            let budget = pipeline_flow_budget(f, &input, &PipelineStdDev::exact()).unwrap();
            rows.insert(
                key("pipeline_flow_budget"),
                budget
                    .iter()
                    .map(|x| bits(*x))
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
    }
}

fn snapshot() -> Rows {
    let mut rows = signatures();
    rows.extend(scalar_rows());
    rows
}

fn check_pins(pinned: &str, actual: &Rows) -> Result<(), String> {
    for line in pinned
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let (key, expected) = line
            .split_once('\t')
            .ok_or_else(|| format!("bad pin: {line}"))?;
        if actual.get(key).map(String::as_str) != Some(expected) {
            return Err(format!("plain API changed or missing: {key}"));
        }
    }
    Ok(())
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() {
    let data = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/plain_api.txt"
    ))
    .unwrap();
    let actual = snapshot();
    assert!(data.lines().filter(|l| l.starts_with("bits:")).count() >= 366);
    assert_eq!(check_pins(&data, &actual), Ok(()));
    // Given the real baseline, changing any signature or result must identify its function.
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let (key, expected) = line.split_once('\t').unwrap();
        let mut changed = Rows::from([(key.to_owned(), format!("{expected}changed"))]);
        let failure = check_pins(line, &changed).unwrap_err();
        assert!(failure.contains(key), "{failure}");
        changed.clear();
        assert!(check_pins(line, &changed).unwrap_err().contains(key));
    }
}

#[test]
fn changed_or_missing_pins_name_the_function_and_additions_are_allowed() {
    let original = Rows::from([
        ("rust:example".into(), "example(x:f64)->f64".into()),
        ("bits:example:f64:0".into(), "42".into()),
    ]);
    for key in original.keys() {
        let pin = format!("{}\t{}", key, original.get(key).unwrap());
        let mut changed = original.clone();
        changed.insert(key.clone(), "changed".into());
        assert!(check_pins(&pin, &changed).unwrap_err().contains("example"));
        changed.remove(key);
        assert!(check_pins(&pin, &changed).unwrap_err().contains("example"));
        let mut added = original.clone();
        added.insert("rust:new_function".into(), "new_function()".into());
        assert_eq!(check_pins(&pin, &added), Ok(()));
    }
}

#[test]
fn uncertainty_table_covers_public_functions() {
    let document = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/uncertainty-scope.md"
    ))
    .unwrap();
    for key in signatures().keys().filter(|k| k.starts_with("rust:")) {
        let name = key.strip_prefix("rust:").unwrap();
        let prefix = format!("| `{name}` |");
        let row = document
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("uncertainty table missing {name}"));
        assert!(
            row.contains("| In scope |") || row.contains("| Out of scope: "),
            "{name}"
        );
    }
}

#[test]
#[ignore = "explicit snapshot generator; writes only to stdout"]
fn emit_plain_api_snapshot() {
    let mut out = std::io::stdout().lock();
    for (key, value) in snapshot() {
        writeln!(out, "PIN\t{key}\t{value}").unwrap();
    }
}

#[test]
fn libm_has_the_exact_version_in_each_manifest() {
    // One libm version for all ricemath libraries; another one makes two libraries unusable together.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("Cargo.toml has no libm line");
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!line.contains("force-soft-floats"), "{line}");
}
