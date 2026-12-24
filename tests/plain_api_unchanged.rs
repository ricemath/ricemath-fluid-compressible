//! Plain API compatibility snapshot (not an independent mathematical oracle).
//! Regenerate explicitly: `python3 tools/oracle/gen_plain_api.py`
//! Tests only read `tests/data/plain_api.txt`; the generator owns all writes.

use ricemath_fluid_compressible::*;
use ricemath_fluid_compressible::{conical::*, reflection::*, shock_polar::*, vibrational::*};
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
    rows
}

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
