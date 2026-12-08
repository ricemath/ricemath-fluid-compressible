//! Executable README examples and checks that the landing page matches the public API.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, isentropic_density_ratio, isentropic_pressure_ratio, isentropic_temperature_ratio,
    };
    let gamma = 1.4_f64;
    let mach = 2.0;
    let temperature_ratio = isentropic_temperature_ratio(gamma, mach)?;
    let pressure_ratio = isentropic_pressure_ratio(gamma, mach)?;
    let density_ratio = isentropic_density_ratio(gamma, mach)?;
    assert!((pressure_ratio / density_ratio - temperature_ratio).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn readme_sections_follow_the_requested_order() {
    // Given the landing page, when headings are read, then all sections appear in order.
    let headings: Vec<_> = include_str!("../README.md")
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Example",
            "## What you can calculate",
            "## Function index",
            "## Errors and input rules",
            "## Number types",
            "## Accuracy and validation",
            "## Other languages",
            "## Citations and licence",
        ]
    );
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when the index is read, then every function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names,
        );
        for name in names.split([',', '}']).map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert_eq!(
                    readme.matches(&format!("| `{name}` |")).count(),
                    1,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the Rust block, when compared with its test body, then no example can drift.
    let readme = include_str!("../README.md");
    assert_eq!(readme.matches("```rust\n").count(), 1);
    let block = readme
        .split("```rust\n")
        .nth(1)
        .unwrap_or_default()
        .split("\n```")
        .next()
        .unwrap_or_default();
    let source = include_str!("doc_examples.rs");
    let body = source
        .split(
            "fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_compressible::Error> {\n",
        )
        .nth(1)
        .unwrap_or_default()
        .split("\n}")
        .next()
        .unwrap_or_default();
    let unindented: Vec<_> = body
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect();
    assert_eq!(block, unindented.join("\n"));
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
