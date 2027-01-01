//! Executable README examples and checks that the landing page matches the public API.

use core::cell::RefCell;
use ricemath_fluid_compressible::pipe_flow::{
    adiabatic_mass_flux, isothermal_choke_pressure_ratio, isothermal_inlet_pressure,
    isothermal_mass_flux, isothermal_outlet_pressure, volumetric_flow_at_reference,
};
use ricemath_fluid_compressible::{
    Regime, ShockBranch, expansion_fan_mach, fanno_density_ratio, fanno_friction_parameter,
    fanno_mach_from_friction_parameter, fanno_mach_from_pressure_ratio,
    fanno_mach_from_temperature_ratio, fanno_mach_from_total_pressure_ratio, fanno_pressure_ratio,
    fanno_temperature_ratio, fanno_total_pressure_ratio, fanno_velocity_ratio,
    isentropic_area_ratio, isentropic_density_ratio, isentropic_mach_from_area_ratio,
    isentropic_mach_from_density_ratio, isentropic_mach_from_pressure_ratio,
    isentropic_mach_from_temperature_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio, mach_angle, normal_shock_density_ratio, normal_shock_mach,
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_mach_from_total_pressure_ratio, normal_shock_pitot_ratio,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
    oblique_shock_deflection, oblique_shock_downstream_mach, oblique_shock_max_deflection,
    oblique_shock_max_deflection_wave_angle, oblique_shock_sonic_deflection,
    oblique_shock_sonic_wave_angle, oblique_shock_wave_angle, prandtl_meyer_angle,
    prandtl_meyer_mach, prandtl_meyer_max_angle, rayleigh_density_ratio,
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio, rayleigh_pressure_ratio,
    rayleigh_temperature_ratio, rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio,
    rayleigh_velocity_ratio,
};

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Stores the text that a quick start program prints.
fn record(text: &str) {
    OUT.with(|out| out.borrow_mut().push_str(text));
}

/// Returns and clears the text that a quick start program printed.
fn take_output() -> String {
    OUT.with(|out| core::mem::take(&mut *out.borrow_mut()))
}

/// The quick start programs of README.md. Their `println!` stores text so that a test can read it.
mod quick_start {
    macro_rules! println {
        ($($arg:tt)*) => {
            $crate::record(&format!("{}\n", format!($($arg)*)))
        };
    }

    pub(crate) mod result {
        // README quick start result begin
        use ricemath_fluid_compressible::{Error, isentropic_pressure_ratio};

        fn main() -> Result<(), Error> {
            let pressure_ratio = isentropic_pressure_ratio(1.4_f64, 2.0)?;
            println!("p0/p = {pressure_ratio:.4}");
            Ok(())
        }
        // README quick start result end

        pub(crate) fn run() {
            main().expect("the quick start program gives a result");
        }
    }

    pub(crate) mod error {
        // README quick start error begin
        use ricemath_fluid_compressible::isentropic_pressure_ratio;

        fn main() {
            match isentropic_pressure_ratio(1.0_f64, 2.0) {
                Ok(ratio) => println!("p0/p = {ratio}"),
                Err(error) => println!("error: {error}"),
            }
        }
        // README quick start error end

        pub(crate) fn run() {
            main();
        }
    }
}

/// Splits a Markdown page into its fenced code blocks: (language, text).
fn code_blocks(page: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;
    for line in page.lines() {
        if let Some((_, lines)) = current.as_mut() {
            if line == "```" {
                let (language, lines) = current.take().unwrap_or_default();
                blocks.push((language, lines.join("\n")));
            } else {
                lines.push(line);
            }
        } else if let Some(language) = line.strip_prefix("```") {
            current = Some((language.to_string(), Vec::new()));
        }
    }
    blocks
}

/// Returns the lines between two markers of this file, without the indent of the markers.
fn program_in_source(name: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let begin = format!("// README quick start {name} begin");
    let end = format!("// README quick start {name} end");
    let mut lines = source.lines().skip_while(|line| line.trim() != begin);
    let indent = lines
        .next()
        .map_or(0, |line| line.len() - line.trim_start().len());
    let body: Vec<_> = lines
        .take_while(|line| line.trim() != end)
        .map(|line| line.get(indent..).unwrap_or_default().trim_end())
        .collect();
    body.join("\n").trim_end().to_string()
}

fn num(args: &[&str], index: usize) -> f64 {
    let text = args[index].trim_end_matches("_f64");
    text.parse().unwrap_or_else(|_| panic!("number {text}"))
}

fn regime(args: &[&str], index: usize) -> Regime {
    match args[index] {
        "Regime::Subsonic" => Regime::Subsonic,
        "Regime::Supersonic" => Regime::Supersonic,
        other => panic!("regime {other}"),
    }
}

fn branch(args: &[&str], index: usize) -> ShockBranch {
    match args[index] {
        "ShockBranch::Weak" => ShockBranch::Weak,
        "ShockBranch::Strong" => ShockBranch::Strong,
        other => panic!("branch {other}"),
    }
}

/// Calls the function with this name on the arguments of an example and prints its `Debug` text.
fn call_by_name(name: &str, args: &[&str]) -> String {
    call_first_half(name, args)
        .or_else(|| call_second_half(name, args))
        .or_else(|| call_batch(name, args))
        .unwrap_or_else(|| panic!("the README example calls an unknown function {name}"))
}

/// Executes the slice examples, including their documented empty-input behavior.
fn call_batch(name: &str, args: &[&str]) -> Option<String> {
    if name == "batch_kernel" {
        return Some(format!("{:?}", ricemath_fluid_compressible::batch_kernel()));
    }
    macro_rules! run {
        ($($batch:ident),+) => {
            match name {
                $(stringify!($batch) => {
                    assert_eq!(args, ["&[]", "&[]", "&mut out"]);
                    let mut out = [Ok(0.0_f64); 0];
                    Some(format!("{:?}", ricemath_fluid_compressible::$batch(
                        &[], &[], &mut out,
                    )))
                },)+
                _ => None,
            }
        };
    }
    run!(
        isentropic_temperature_ratio_batch,
        normal_shock_pressure_ratio_batch
    )
}

/// Calls the isentropic, normal shock and oblique shock functions.
fn call_first_half(name: &str, args: &[&str]) -> Option<String> {
    macro_rules! run {
        ($f:ident, $($kind:ident $index:literal),+) => {
            Some(format!("{:?}", $f($($kind(args, $index)),+)))
        };
    }
    match name {
        "isentropic_temperature_ratio" => run!(isentropic_temperature_ratio, num 0, num 1),
        "isentropic_pressure_ratio" => run!(isentropic_pressure_ratio, num 0, num 1),
        "isentropic_density_ratio" => run!(isentropic_density_ratio, num 0, num 1),
        "isentropic_area_ratio" => run!(isentropic_area_ratio, num 0, num 1),
        "isentropic_mach_from_temperature_ratio" => {
            run!(isentropic_mach_from_temperature_ratio, num 0, num 1)
        }
        "isentropic_mach_from_pressure_ratio" => {
            run!(isentropic_mach_from_pressure_ratio, num 0, num 1)
        }
        "isentropic_mach_from_density_ratio" => {
            run!(isentropic_mach_from_density_ratio, num 0, num 1)
        }
        "isentropic_mach_from_area_ratio" => {
            run!(isentropic_mach_from_area_ratio, num 0, num 1, regime 2)
        }
        "normal_shock_mach" => run!(normal_shock_mach, num 0, num 1),
        "normal_shock_pressure_ratio" => run!(normal_shock_pressure_ratio, num 0, num 1),
        "normal_shock_density_ratio" => run!(normal_shock_density_ratio, num 0, num 1),
        "normal_shock_temperature_ratio" => run!(normal_shock_temperature_ratio, num 0, num 1),
        "normal_shock_total_pressure_ratio" => {
            run!(normal_shock_total_pressure_ratio, num 0, num 1)
        }
        "normal_shock_pitot_ratio" => run!(normal_shock_pitot_ratio, num 0, num 1),
        "normal_shock_mach_from_pressure_ratio" => {
            run!(normal_shock_mach_from_pressure_ratio, num 0, num 1)
        }
        "normal_shock_mach_from_density_ratio" => {
            run!(normal_shock_mach_from_density_ratio, num 0, num 1)
        }
        "normal_shock_mach_from_temperature_ratio" => {
            run!(normal_shock_mach_from_temperature_ratio, num 0, num 1)
        }
        "normal_shock_mach_from_downstream_mach" => {
            run!(normal_shock_mach_from_downstream_mach, num 0, num 1)
        }
        "normal_shock_mach_from_total_pressure_ratio" => {
            run!(normal_shock_mach_from_total_pressure_ratio, num 0, num 1)
        }
        "oblique_shock_deflection" => run!(oblique_shock_deflection, num 0, num 1, num 2),
        "oblique_shock_downstream_mach" => run!(oblique_shock_downstream_mach, num 0, num 1, num 2),
        "oblique_shock_max_deflection" => run!(oblique_shock_max_deflection, num 0, num 1),
        "oblique_shock_max_deflection_wave_angle" => {
            run!(oblique_shock_max_deflection_wave_angle, num 0, num 1)
        }
        "oblique_shock_sonic_wave_angle" => run!(oblique_shock_sonic_wave_angle, num 0, num 1),
        "oblique_shock_sonic_deflection" => run!(oblique_shock_sonic_deflection, num 0, num 1),
        "oblique_shock_wave_angle" => run!(oblique_shock_wave_angle, num 0, num 1, num 2, branch 3),
        _ => None,
    }
}

/// Calls the Prandtl-Meyer, Fanno and Rayleigh functions.
fn call_second_half(name: &str, args: &[&str]) -> Option<String> {
    macro_rules! run {
        ($f:ident, $($kind:ident $index:literal),+) => {
            Some(format!("{:?}", $f($($kind(args, $index)),+)))
        };
    }
    match name {
        "prandtl_meyer_angle" => run!(prandtl_meyer_angle, num 0, num 1),
        "prandtl_meyer_max_angle" => run!(prandtl_meyer_max_angle, num 0),
        "prandtl_meyer_mach" => run!(prandtl_meyer_mach, num 0, num 1),
        "expansion_fan_mach" => run!(expansion_fan_mach, num 0, num 1, num 2),
        "mach_angle" => run!(mach_angle, num 0),
        "fanno_temperature_ratio" => run!(fanno_temperature_ratio, num 0, num 1),
        "fanno_pressure_ratio" => run!(fanno_pressure_ratio, num 0, num 1),
        "fanno_density_ratio" => run!(fanno_density_ratio, num 0, num 1),
        "fanno_velocity_ratio" => run!(fanno_velocity_ratio, num 0, num 1),
        "fanno_total_pressure_ratio" => run!(fanno_total_pressure_ratio, num 0, num 1),
        "fanno_friction_parameter" => run!(fanno_friction_parameter, num 0, num 1),
        "fanno_mach_from_friction_parameter" => {
            run!(fanno_mach_from_friction_parameter, num 0, num 1, regime 2)
        }
        "fanno_mach_from_total_pressure_ratio" => {
            run!(fanno_mach_from_total_pressure_ratio, num 0, num 1, regime 2)
        }
        "fanno_mach_from_temperature_ratio" => {
            run!(fanno_mach_from_temperature_ratio, num 0, num 1)
        }
        "fanno_mach_from_pressure_ratio" => run!(fanno_mach_from_pressure_ratio, num 0, num 1),
        "rayleigh_pressure_ratio" => run!(rayleigh_pressure_ratio, num 0, num 1),
        "rayleigh_temperature_ratio" => run!(rayleigh_temperature_ratio, num 0, num 1),
        "rayleigh_density_ratio" => run!(rayleigh_density_ratio, num 0, num 1),
        "rayleigh_velocity_ratio" => run!(rayleigh_velocity_ratio, num 0, num 1),
        "rayleigh_total_temperature_ratio" => run!(rayleigh_total_temperature_ratio, num 0, num 1),
        "rayleigh_total_pressure_ratio" => run!(rayleigh_total_pressure_ratio, num 0, num 1),
        "rayleigh_mach_from_total_temperature_ratio" => {
            run!(rayleigh_mach_from_total_temperature_ratio, num 0, num 1, regime 2)
        }
        "rayleigh_mach_from_total_pressure_ratio" => {
            run!(rayleigh_mach_from_total_pressure_ratio, num 0, num 1, regime 2)
        }
        "rayleigh_mach_from_pressure_ratio" => {
            run!(rayleigh_mach_from_pressure_ratio, num 0, num 1)
        }
        "isothermal_choke_pressure_ratio" => run!(isothermal_choke_pressure_ratio, num 0),
        "isothermal_mass_flux" => {
            run!(isothermal_mass_flux, num 0, num 1, num 2, num 3, num 4, num 5, num 6)
        }
        "isothermal_outlet_pressure" => {
            run!(isothermal_outlet_pressure, num 0, num 1, num 2, num 3, num 4, num 5, num 6)
        }
        "isothermal_inlet_pressure" => {
            run!(isothermal_inlet_pressure, num 0, num 1, num 2, num 3, num 4, num 5, num 6)
        }
        "adiabatic_mass_flux" => {
            run!(adiabatic_mass_flux, num 0, num 1, num 2, num 3, num 4, num 5)
        }
        "volumetric_flow_at_reference" => {
            run!(volumetric_flow_at_reference, num 0, num 1, num 2, num 3)
        }
        _ => None,
    }
}

/// Returns each README Rust block that has a text block right after it: (Rust, expected output).
fn examples_with_output() -> Vec<(String, String)> {
    let blocks = code_blocks(include_str!("../README.md"));
    blocks
        .windows(2)
        .filter(|pair| pair[0].0 == "rust" && pair[1].0 == "text")
        .map(|pair| (pair[0].1.clone(), pair[1].1.clone()))
        .collect()
}

#[test]
fn readme_quick_start_programs_match_their_tested_copies() {
    // Given the quick start programs, when they run, then each prints the block after it.
    let examples = examples_with_output();
    let result_program = program_in_source("result");
    let error_program = program_in_source("error");
    let (result_block, result_text) = &examples[0];
    let (error_block, error_text) = &examples[1];
    assert_eq!(*result_block, result_program);
    assert_eq!(*error_block, error_program);
    take_output();
    quick_start::result::run();
    assert_eq!(take_output().trim_end(), result_text.trim_end());
    quick_start::error::run();
    assert_eq!(take_output().trim_end(), error_text.trim_end());
    assert!(error_text.starts_with("error: "), "{error_text}");
}

/// The names that `src/generated/` declares. A tool writes their documentation from the plain function.
fn generated_names() -> Vec<String> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("pub fn ") {
                names.push(
                    rest.split(['(', '<'])
                        .next()
                        .unwrap_or_default()
                        .to_string(),
                );
            }
        }
    }
    names
}

fn is_uncertain_name(name: &str) -> bool {
    name.ends_with("_u") || name.ends_with("_u_f32") || name.ends_with("_propagate")
}

#[test]
fn readme_function_examples_run_and_print_their_result() {
    // Given each function example, when it runs, then it prints the text block after it.
    let examples = examples_with_output();
    let mut seen = Vec::new();
    for (code, expected) in examples.iter().skip(2) {
        // A call may be broken over several lines; join it up to its `;`.
        let call = code
            .split_once("let result =")
            .and_then(|(_, rest)| rest.split_once(';'))
            .map_or_else(
                || panic!("no call in {code}"),
                |(call, _)| call.split_whitespace().collect::<Vec<_>>().join(" "),
            );
        let (name, args) = call
            .trim_end_matches(')')
            .split_once('(')
            .unwrap_or_else(|| panic!("bad call {call}"));
        assert!(
            code.split(';').next().unwrap_or_default().contains(name),
            "the use line must import {name}"
        );
        assert!(code.contains("println!(\"{result:?}\");"), "{name}");
        let args: Vec<&str> = args
            .split(',')
            .map(str::trim)
            .filter(|arg| !arg.is_empty())
            .collect();
        let expected = expected.clone();
        if name == "batch_kernel" {
            assert_eq!(expected, "\"scalar\"");
        }
        #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
        let expected = if name == "batch_kernel"
            && std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RICEMATH_COMPRESSIBLE_FORCE_SCALAR").is_none()
        {
            "\"avx2\"".to_string()
        } else {
            expected
        };
        assert_eq!(call_by_name(name, &args), expected, "{name}");
        seen.push(name.to_string());
    }
    let root = include_str!("../src/lib.rs");
    let generated = generated_names();
    let mut exported = 0;
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names,
        );
        for name in names.split([',', '}']).map(str::trim) {
            if generated.iter().any(|g| g == name) {
                continue;
            }
            if is_uncertain_name(name) {
                // The uncertain forms have a heading of their own, not an example.
                assert_eq!(
                    include_str!("../README.md")
                        .matches(&format!("\n### `{name}`\n"))
                        .count(),
                    1,
                    "{name}"
                );
            } else if name.starts_with(char::is_lowercase) {
                exported += 1;
                assert_eq!(seen.iter().filter(|s| *s == name).count(), 1, "{name}");
            }
        }
    }
    // The `pipe_flow` functions are used by their module path (not re-exported at the root, so the
    // Go port list stays the same); each has one README example too.
    let module_only = [
        "isothermal_choke_pressure_ratio",
        "isothermal_mass_flux",
        "isothermal_outlet_pressure",
        "isothermal_inlet_pressure",
        "adiabatic_mass_flux",
        "volumetric_flow_at_reference",
    ];
    for name in module_only {
        assert_eq!(seen.iter().filter(|s| *s == name).count(), 1, "{name}");
    }
    assert_eq!(exported + module_only.len(), seen.len());
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when the index is read, then every function has one row.
    let root = include_str!("../src/lib.rs");
    let generated = generated_names();
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names,
        );
        for name in names.split([',', '}']).map(str::trim) {
            if generated.iter().any(|g| g == name) {
                continue;
            }
            if is_uncertain_name(name) {
                continue;
            }
            if name.starts_with(char::is_lowercase) {
                assert_eq!(
                    readme
                        .matches(&format!("\n- [`{name}`](#{name}): returns "))
                        .count(),
                    1,
                    "{name}"
                );
                assert_eq!(
                    readme.matches(&format!("\n### `{name}`\n")).count(),
                    1,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn guide_isentropic_ratios_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, Regime, isentropic_area_ratio, isentropic_mach_from_area_ratio,
        isentropic_pressure_ratio, isentropic_temperature_ratio,
    };
    let gamma = 1.4_f64;
    let mach = 2.0;
    let t0_over_t = isentropic_temperature_ratio(gamma, mach)?;
    let p0_over_p = isentropic_pressure_ratio(gamma, mach)?;
    let area_ratio = isentropic_area_ratio(gamma, mach)?;
    println!("T0/T = {t0_over_t}, p0/p = {p0_over_p}, A/A* = {area_ratio}");
    let back = isentropic_mach_from_area_ratio(gamma, area_ratio, Regime::Supersonic)?;
    assert!((back - mach).abs() < 1e-9);
    assert!((t0_over_t - 1.8).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn guide_isentropic_ratios_block_2() {
    use ricemath_fluid_compressible::{Error, isentropic_temperature_ratio};
    let result = isentropic_temperature_ratio(1.0_f64, 2.0);
    println!("{result:?}");
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
}

#[test]
fn guide_normal_shock_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, normal_shock_mach, normal_shock_mach_from_pressure_ratio,
        normal_shock_pressure_ratio, normal_shock_total_pressure_ratio,
    };
    let gamma = 1.4_f64;
    let mach1 = 2.0;
    let m2 = normal_shock_mach(gamma, mach1)?;
    let p2_over_p1 = normal_shock_pressure_ratio(gamma, mach1)?;
    let p02_over_p01 = normal_shock_total_pressure_ratio(gamma, mach1)?;
    println!("M2 = {m2}, p2/p1 = {p2_over_p1}, p02/p01 = {p02_over_p01}");
    let upstream = normal_shock_mach_from_pressure_ratio(gamma, p2_over_p1)?;
    assert!((upstream - mach1).abs() < 1e-9);
    assert!((p2_over_p1 - 4.5).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn guide_normal_shock_block_2() {
    use ricemath_fluid_compressible::{Error, normal_shock_mach};
    let result = normal_shock_mach(1.4_f64, 0.8);
    println!("{result:?}");
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "mach", .. })
    ));
}

#[test]
fn guide_oblique_shock_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, ShockBranch, oblique_shock_deflection, oblique_shock_downstream_mach,
        oblique_shock_max_deflection, oblique_shock_wave_angle,
    };
    let gamma = 1.4_f64;
    let mach = 2.0;
    let theta = 10.0_f64.to_radians();
    let beta = oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Weak)?;
    let m2 = oblique_shock_downstream_mach(gamma, mach, beta)?;
    let theta_max = oblique_shock_max_deflection(gamma, mach)?;
    println!(
        "beta = {} deg, M2 = {m2}, theta_max = {} deg",
        beta.to_degrees(),
        theta_max.to_degrees()
    );
    let theta_back = oblique_shock_deflection(gamma, mach, beta)?;
    assert!((theta_back - theta).abs() < 1e-9);
    assert!(theta < theta_max);
    Ok::<(), Error>(())
}

#[test]
fn guide_oblique_shock_block_2() {
    use ricemath_fluid_compressible::{Error, ShockBranch, oblique_shock_wave_angle};
    let result = oblique_shock_wave_angle(1.4_f64, 2.0, 40.0_f64.to_radians(), ShockBranch::Weak);
    println!("{result:?}");
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn guide_prandtl_meyer_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, expansion_fan_mach, mach_angle, prandtl_meyer_angle, prandtl_meyer_mach,
    };
    let gamma = 1.4_f64;
    let nu = prandtl_meyer_angle(gamma, 2.0)?;
    let turn = 10.0_f64.to_radians();
    let m2 = expansion_fan_mach(gamma, 2.0, turn)?;
    let mu = mach_angle(2.0_f64)?;
    println!(
        "nu(2) = {} deg, M2 = {m2}, mu = {} deg",
        nu.to_degrees(),
        mu.to_degrees()
    );
    let back = prandtl_meyer_mach(gamma, nu + turn)?;
    assert!((back - m2).abs() < 1e-9);
    assert!((mu.to_degrees() - 30.0).abs() < 1e-9);
    Ok::<(), Error>(())
}

#[test]
fn guide_prandtl_meyer_block_2() {
    use ricemath_fluid_compressible::{Error, expansion_fan_mach, prandtl_meyer_max_angle};
    let nu_max = prandtl_meyer_max_angle(1.4_f64).unwrap();
    let result = expansion_fan_mach(1.4_f64, 2.0, nu_max);
    println!("{result:?}");
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn guide_fanno_flow_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, Regime, fanno_friction_parameter, fanno_mach_from_friction_parameter,
        fanno_pressure_ratio,
    };
    let gamma = 1.4_f64;
    let mach1 = 2.0;
    let duct = 0.1;
    let inlet = fanno_friction_parameter(gamma, mach1)?;
    let mach2 = fanno_mach_from_friction_parameter(gamma, inlet - duct, Regime::Supersonic)?;
    let p2_over_p1 = fanno_pressure_ratio(gamma, mach2)? / fanno_pressure_ratio(gamma, mach1)?;
    println!("4fL*/D = {inlet}, M2 = {mach2}, p2/p1 = {p2_over_p1}");
    assert!(mach2 > 1.0 && mach2 < mach1);
    Ok::<(), Error>(())
}

#[test]
fn guide_fanno_flow_block_2() {
    use ricemath_fluid_compressible::{Error, Regime, fanno_mach_from_friction_parameter};
    let result = fanno_mach_from_friction_parameter(1.4_f64, 1.0, Regime::Supersonic);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn guide_rayleigh_flow_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, Regime, rayleigh_mach_from_total_temperature_ratio, rayleigh_pressure_ratio,
        rayleigh_total_temperature_ratio,
    };
    let gamma = 1.4_f64;
    let mach1 = 0.3;
    let t02_over_t01 = 2.0;
    let inlet = rayleigh_total_temperature_ratio(gamma, mach1)?;
    let exit = inlet * t02_over_t01;
    let mach2 = rayleigh_mach_from_total_temperature_ratio(gamma, exit, Regime::Subsonic)?;
    let p2_over_p1 =
        rayleigh_pressure_ratio(gamma, mach2)? / rayleigh_pressure_ratio(gamma, mach1)?;
    println!("T01/T0* = {inlet}, M2 = {mach2}, p2/p1 = {p2_over_p1}");
    assert!(mach2 > mach1 && mach2 < 1.0);
    Ok::<(), Error>(())
}

#[test]
fn guide_rayleigh_flow_block_2() {
    use ricemath_fluid_compressible::{Error, Regime, rayleigh_mach_from_total_temperature_ratio};
    let result = rayleigh_mach_from_total_temperature_ratio(1.4_f64, 1.1, Regime::Subsonic);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn guide_and_readme_links_resolve_to_files() {
    // Given README.md and every guide page, when each local link is followed, then a file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        pages.push(entry.unwrap().path());
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for rest in text.split("](").skip(1) {
            let link = rest.split(')').next().unwrap_or_default();
            let path = link.split('#').next().unwrap_or_default();
            if path.is_empty() || path.starts_with("https://") {
                continue;
            }
            let target = page.parent().unwrap().join(path);
            assert!(target.exists(), "{}: {link}", page.display());
        }
    }
}

#[test]
fn guide_index_lists_every_page() {
    // Given the guide folder, when the index is read, then every other page is linked.
    let guide = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let index = std::fs::read_to_string(guide.join("index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    for entry in std::fs::read_dir(guide).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name != "index.md" {
            assert!(index.contains(&format!("]({name})")), "{name}");
        }
    }
}
