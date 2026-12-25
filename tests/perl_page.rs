//! Checks the examples of docs/perl.md. Perl may be missing on the machine of the gate, so each
//! Perl example block is replayed here through the Rust functions that the Perl binding calls,
//! and its printed result is compared with the text block that follows it.
//! Run with `RICEMATH_PAGE_UPDATE=1` to write the replayed output into the page.

use ricemath_fluid_compressible::*;

const PAGE: &str = "docs/perl.md";

enum Arg {
    Num(f64, f32),
    Word(String),
}

impl Arg {
    fn parse(s: &str) -> Arg {
        let s = s.trim();
        match s.strip_prefix('\'') {
            Some(w) => Arg::Word(w.trim_end_matches('\'').to_lowercase()),
            None => Arg::Num(
                s.parse().unwrap_or_else(|_| panic!("number expected: {s}")),
                s.parse().unwrap_or_else(|_| panic!("number expected: {s}")),
            ),
        }
    }
    fn n(&self) -> f64 {
        match self {
            Arg::Num(v, _) => *v,
            Arg::Word(w) => panic!("number expected: {w}"),
        }
    }
    fn f(&self) -> f32 {
        match self {
            Arg::Num(_, v) => *v,
            Arg::Word(w) => panic!("number expected: {w}"),
        }
    }
    fn regime(&self) -> Regime {
        match self {
            Arg::Word(w) if w == "subsonic" => Regime::Subsonic,
            Arg::Word(w) if w == "supersonic" => Regime::Supersonic,
            _ => panic!("regime expected"),
        }
    }
    fn branch(&self) -> ShockBranch {
        match self {
            Arg::Word(w) if w == "weak" => ShockBranch::Weak,
            Arg::Word(w) if w == "strong" => ShockBranch::Strong,
            _ => panic!("branch expected"),
        }
    }
}

macro_rules! one {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f()).map(f64::from))
        } else {
            Some($f($a[0].n()))
        }
    };
}
macro_rules! two {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f(), $a[1].f()).map(f64::from))
        } else {
            Some($f($a[0].n(), $a[1].n()))
        }
    };
}
macro_rules! three {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f(), $a[1].f(), $a[2].f()).map(f64::from))
        } else {
            Some($f($a[0].n(), $a[1].n(), $a[2].n()))
        }
    };
}
macro_rules! four {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f(), $a[1].f(), $a[2].f(), $a[3].f()).map(f64::from))
        } else {
            Some($f($a[0].n(), $a[1].n(), $a[2].n(), $a[3].n()))
        }
    };
}
macro_rules! regime {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f(), $a[1].f(), $a[2].regime()).map(f64::from))
        } else {
            Some($f($a[0].n(), $a[1].n(), $a[2].regime()))
        }
    };
}
macro_rules! branch {
    ($f:path, $a:expr, $s:expr) => {
        if $s {
            Some($f($a[0].f(), $a[1].f(), $a[2].f(), $a[3].branch()).map(f64::from))
        } else {
            Some($f($a[0].n(), $a[1].n(), $a[2].n(), $a[3].branch()))
        }
    };
}

fn call(name: &str, a: &[Arg], single: bool) -> Result<f64, Error> {
    call_x28(name, a, single)
        .or_else(|| call_pipe(name, a, single))
        .or_else(|| call_isentropic(name, a, single))
        .or_else(|| call_fanno(name, a, single))
        .or_else(|| call_normal(name, a, single))
        .or_else(|| call_oblique(name, a, single))
        .or_else(|| call_rayleigh(name, a, single))
        .unwrap_or_else(|| panic!("unknown function {name}"))
}

/// Pipe-flow functions that return a list give the first number of it, as `(f(...))[0]` does in Perl.
fn call_pipe(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    use ricemath_fluid_compressible::pipe_flow as p;
    match name {
        "isothermal_choke_pressure_ratio" => Some(if single {
            p::isothermal_choke_pressure_ratio(a[0].f()).map(f64::from)
        } else {
            p::isothermal_choke_pressure_ratio(a[0].n())
        }),
        "isothermal_mass_flux" => Some(if single {
            p::isothermal_mass_flux(
                a[0].f(),
                a[1].f(),
                a[2].f(),
                a[3].f(),
                a[4].f(),
                a[5].f(),
                a[6].f(),
            )
            .map(|x| f64::from(x.mass_flux))
        } else {
            p::isothermal_mass_flux(
                a[0].n(),
                a[1].n(),
                a[2].n(),
                a[3].n(),
                a[4].n(),
                a[5].n(),
                a[6].n(),
            )
            .map(|x| x.mass_flux)
        }),
        "adiabatic_mass_flux" => Some(if single {
            p::adiabatic_mass_flux(a[0].f(), a[1].f(), a[2].f(), a[3].f(), a[4].f(), a[5].f())
                .map(|x| f64::from(x.mass_flux))
        } else {
            p::adiabatic_mass_flux(a[0].n(), a[1].n(), a[2].n(), a[3].n(), a[4].n(), a[5].n())
                .map(|x| x.mass_flux)
        }),
        "volumetric_flow_at_reference" => four!(p::volumetric_flow_at_reference, a, single),
        _ => call_pipe_pressure(name, a, single),
    }
}

/// Isothermal inlet and outlet pressure take seven arguments.
fn call_pipe_pressure(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    use ricemath_fluid_compressible::pipe_flow as p;
    match name {
        "isothermal_outlet_pressure" => Some(if single {
            p::isothermal_outlet_pressure(
                a[0].f(),
                a[1].f(),
                a[2].f(),
                a[3].f(),
                a[4].f(),
                a[5].f(),
                a[6].f(),
            )
            .map(f64::from)
        } else {
            p::isothermal_outlet_pressure(
                a[0].n(),
                a[1].n(),
                a[2].n(),
                a[3].n(),
                a[4].n(),
                a[5].n(),
                a[6].n(),
            )
        }),
        "isothermal_inlet_pressure" => Some(if single {
            p::isothermal_inlet_pressure(
                a[0].f(),
                a[1].f(),
                a[2].f(),
                a[3].f(),
                a[4].f(),
                a[5].f(),
                a[6].f(),
            )
            .map(f64::from)
        } else {
            p::isothermal_inlet_pressure(
                a[0].n(),
                a[1].n(),
                a[2].n(),
                a[3].n(),
                a[4].n(),
                a[5].n(),
                a[6].n(),
            )
        }),
        _ => None,
    }
}

/// Functions that return a list give the first number of it, as `(f(...))[0]` does in Perl.
fn call_x28(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    use ricemath_fluid_compressible::{
        conical as c, reflection as r, shock_polar as p, vibrational as v,
    };
    match name {
        "conical_shock_flow_taylor_maccoll" => Some(if single {
            c::conical_shock_flow_taylor_maccoll(a[0].f(), a[1].f(), a[2].f())
                .map(|x| f64::from(x.cone_angle))
        } else {
            c::conical_shock_flow_taylor_maccoll(a[0].n(), a[1].n(), a[2].n()).map(|x| x.cone_angle)
        }),
        "conical_shock_max_cone_angle_taylor_maccoll" => {
            two!(c::conical_shock_max_cone_angle_taylor_maccoll, a, single)
        }
        "conical_shock_wave_angle_taylor_maccoll" => Some(if single {
            c::conical_shock_wave_angle_taylor_maccoll(a[0].f(), a[1].f(), a[2].f(), a[3].branch())
                .map(f64::from)
        } else {
            c::conical_shock_wave_angle_taylor_maccoll(a[0].n(), a[1].n(), a[2].n(), a[3].branch())
        }),
        "shock_polar_velocity" => Some(if single {
            p::shock_polar_velocity(a[0].f(), a[1].f(), a[2].f()).map(|x| f64::from(x.0))
        } else {
            p::shock_polar_velocity(a[0].n(), a[1].n(), a[2].n()).map(|x| x.0)
        }),
        "shock_polar_pressure" => Some(if single {
            p::shock_polar_pressure(a[0].f(), a[1].f(), a[2].f()).map(|x| f64::from(x.0))
        } else {
            p::shock_polar_pressure(a[0].n(), a[1].n(), a[2].n()).map(|x| x.0)
        }),
        "oblique_shock_regular_reflection" => Some(if single {
            r::oblique_shock_regular_reflection(a[0].f(), a[1].f(), a[2].f(), a[3].branch())
                .map(|x| f64::from(x.deflection))
        } else {
            r::oblique_shock_regular_reflection(a[0].n(), a[1].n(), a[2].n(), a[3].branch())
                .map(|x| x.deflection)
        }),
        "end_wall_reflected_shock_pressure_ratio" => {
            two!(r::end_wall_reflected_shock_pressure_ratio, a, single)
        }
        "vibrational_gamma" => three!(v::vibrational_gamma, a, single),
        "vibrational_isentropic_mach" => four!(v::vibrational_isentropic_mach, a, single),
        "vibrational_isentropic_pressure_ratio" => {
            four!(v::vibrational_isentropic_pressure_ratio, a, single)
        }
        "vibrational_normal_shock" => Some(if single {
            v::vibrational_normal_shock(a[0].f(), a[1].f(), a[2].f(), a[3].f())
                .map(|x| f64::from(x.pressure_ratio))
        } else {
            v::vibrational_normal_shock(a[0].n(), a[1].n(), a[2].n(), a[3].n())
                .map(|x| x.pressure_ratio)
        }),
        _ => None,
    }
}

fn call_isentropic(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    match name {
        "isentropic_temperature_ratio" => two!(isentropic_temperature_ratio, a, single),
        "isentropic_pressure_ratio" => two!(isentropic_pressure_ratio, a, single),
        "isentropic_density_ratio" => two!(isentropic_density_ratio, a, single),
        "isentropic_area_ratio" => two!(isentropic_area_ratio, a, single),
        "isentropic_mach_from_temperature_ratio" => {
            two!(isentropic_mach_from_temperature_ratio, a, single)
        }
        "isentropic_mach_from_pressure_ratio" => {
            two!(isentropic_mach_from_pressure_ratio, a, single)
        }
        "isentropic_mach_from_density_ratio" => two!(isentropic_mach_from_density_ratio, a, single),
        "isentropic_mach_from_area_ratio" => regime!(isentropic_mach_from_area_ratio, a, single),
        _ => None,
    }
}

fn call_fanno(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    match name {
        "fanno_temperature_ratio" => two!(fanno_temperature_ratio, a, single),
        "fanno_pressure_ratio" => two!(fanno_pressure_ratio, a, single),
        "fanno_density_ratio" => two!(fanno_density_ratio, a, single),
        "fanno_velocity_ratio" => two!(fanno_velocity_ratio, a, single),
        "fanno_total_pressure_ratio" => two!(fanno_total_pressure_ratio, a, single),
        "fanno_friction_parameter" => two!(fanno_friction_parameter, a, single),
        "fanno_mach_from_friction_parameter" => {
            regime!(fanno_mach_from_friction_parameter, a, single)
        }
        "fanno_mach_from_total_pressure_ratio" => {
            regime!(fanno_mach_from_total_pressure_ratio, a, single)
        }
        "fanno_mach_from_temperature_ratio" => two!(fanno_mach_from_temperature_ratio, a, single),
        "fanno_mach_from_pressure_ratio" => two!(fanno_mach_from_pressure_ratio, a, single),
        _ => None,
    }
}

fn call_normal(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    match name {
        "normal_shock_mach" => two!(normal_shock_mach, a, single),
        "normal_shock_pressure_ratio" => two!(normal_shock_pressure_ratio, a, single),
        "normal_shock_density_ratio" => two!(normal_shock_density_ratio, a, single),
        "normal_shock_temperature_ratio" => two!(normal_shock_temperature_ratio, a, single),
        "normal_shock_total_pressure_ratio" => two!(normal_shock_total_pressure_ratio, a, single),
        "normal_shock_pitot_ratio" => two!(normal_shock_pitot_ratio, a, single),
        "normal_shock_mach_from_pressure_ratio" => {
            two!(normal_shock_mach_from_pressure_ratio, a, single)
        }
        "normal_shock_mach_from_density_ratio" => {
            two!(normal_shock_mach_from_density_ratio, a, single)
        }
        "normal_shock_mach_from_temperature_ratio" => {
            two!(normal_shock_mach_from_temperature_ratio, a, single)
        }
        "normal_shock_mach_from_downstream_mach" => {
            two!(normal_shock_mach_from_downstream_mach, a, single)
        }
        "normal_shock_mach_from_total_pressure_ratio" => {
            two!(normal_shock_mach_from_total_pressure_ratio, a, single)
        }
        _ => None,
    }
}

fn call_oblique(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    match name {
        "oblique_shock_deflection" => three!(oblique_shock_deflection, a, single),
        "oblique_shock_downstream_mach" => three!(oblique_shock_downstream_mach, a, single),
        "oblique_shock_max_deflection" => two!(oblique_shock_max_deflection, a, single),
        "oblique_shock_max_deflection_wave_angle" => {
            two!(oblique_shock_max_deflection_wave_angle, a, single)
        }
        "oblique_shock_sonic_wave_angle" => two!(oblique_shock_sonic_wave_angle, a, single),
        "oblique_shock_sonic_deflection" => two!(oblique_shock_sonic_deflection, a, single),
        "oblique_shock_wave_angle" => branch!(oblique_shock_wave_angle, a, single),
        "prandtl_meyer_angle" => two!(prandtl_meyer_angle, a, single),
        "prandtl_meyer_max_angle" => one!(prandtl_meyer_max_angle, a, single),
        "prandtl_meyer_mach" => two!(prandtl_meyer_mach, a, single),
        "expansion_fan_mach" => three!(expansion_fan_mach, a, single),
        "mach_angle" => one!(mach_angle, a, single),
        _ => None,
    }
}

fn call_rayleigh(name: &str, a: &[Arg], single: bool) -> Option<Result<f64, Error>> {
    match name {
        "rayleigh_pressure_ratio" => two!(rayleigh_pressure_ratio, a, single),
        "rayleigh_temperature_ratio" => two!(rayleigh_temperature_ratio, a, single),
        "rayleigh_density_ratio" => two!(rayleigh_density_ratio, a, single),
        "rayleigh_velocity_ratio" => two!(rayleigh_velocity_ratio, a, single),
        "rayleigh_total_temperature_ratio" => two!(rayleigh_total_temperature_ratio, a, single),
        "rayleigh_total_pressure_ratio" => two!(rayleigh_total_pressure_ratio, a, single),
        "rayleigh_mach_from_total_temperature_ratio" => {
            regime!(rayleigh_mach_from_total_temperature_ratio, a, single)
        }
        "rayleigh_mach_from_total_pressure_ratio" => {
            regime!(rayleigh_mach_from_total_pressure_ratio, a, single)
        }
        "rayleigh_mach_from_pressure_ratio" => two!(rayleigh_mach_from_pressure_ratio, a, single),
        _ => None,
    }
}

/// Splits a text at the commas that are not inside parentheses.
fn split_top(s: &str) -> Vec<String> {
    let (mut depth, mut cur, mut out) = (0_i32, String::new(), Vec::new());
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Parses `name( a, b )` and runs it. The suffix `_f32` selects single precision.
fn run_call(text: &str) -> Result<f64, Error> {
    let text = text.trim();
    let text = text
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(")[0]"))
        .unwrap_or(text);
    let open = text.find('(').expect("call");
    let close = text.rfind(')').expect("call");
    let full = text[..open].trim();
    let args: Vec<Arg> = split_top(&text[open + 1..close])
        .iter()
        .map(|s| Arg::parse(s))
        .collect();
    match full.strip_suffix("_f32") {
        Some(name) => call(name, &args, true),
        None => call(full, &args, false),
    }
}

fn error_parts(e: &Error) -> (String, String) {
    match e {
        Error::InvalidInput { name, .. } => ("InvalidInput".to_string(), (*name).to_string()),
        Error::NoValue { .. } => ("NoValue".to_string(), String::new()),
        Error::NoConvergence { .. } => ("NoConvergence".to_string(), String::new()),
        _ => panic!("unknown error"),
    }
}

/// Replays the printf lines of a Perl block and returns what Perl prints.
fn render(code: &str) -> String {
    let mut error: Option<Error> = None;
    for line in code.lines() {
        if let Some(i) = line.find("eval {") {
            let call_text = line[i + 6..].split(';').next().expect("eval call");
            error = run_call(call_text).err();
        }
    }
    let mut out = String::new();
    for line in code.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("printf \"") else {
            continue;
        };
        if t.contains("$error") && error.is_none() {
            continue;
        }
        let end = rest.find("\",").expect("format end");
        let fmt = &rest[..end];
        let args = split_top(rest[end + 2..].trim_end_matches(';'));
        let mut vals = args.iter().map(|a| {
            let a = a.trim();
            if a == "ref $error" {
                let (kind, _) = error_parts(error.as_ref().expect("error"));
                format!("Math::RiceMath::FluidCompressible::Error::{kind}")
            } else if a == "$error->field" {
                error_parts(error.as_ref().expect("error")).1
            } else if a == "$error->position" {
                let (_, field) = error_parts(error.as_ref().expect("error"));
                assert_eq!(field, "gamma", "position is known for gamma only");
                "0".to_string()
            } else {
                format!("{:.6}", run_call(a).expect("example call must succeed"))
            }
        });
        let mut chars = fmt.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' && chars.peek() == Some(&'n') {
                chars.next();
                out.push('\n');
            } else if c == '%' {
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
                out.push_str(&vals.next().expect("value for format"));
            } else {
                out.push(c);
            }
        }
    }
    out
}

/// Returns (code, expected text, first and last line index of the text body) for each Perl block.
fn pairs(page: &str) -> Vec<(String, String, usize, usize)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] != "```perl" {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut j = start;
        while lines[j] != "```" {
            j += 1;
        }
        let code = lines[start..j].join("\n") + "\n";
        let mut k = j + 1;
        while lines[k].is_empty() || lines[k].starts_with("<!--") {
            k += 1;
        }
        assert_eq!(
            lines[k], "```text",
            "a Perl block needs a text block: {code}"
        );
        let mut e = k + 1;
        while lines[e] != "```" {
            e += 1;
        }
        found.push((code, lines[k + 1..e].join("\n") + "\n", k + 1, e));
        i = e + 1;
    }
    found
}

#[test]
fn every_perl_example_prints_what_the_page_shows() {
    // Given each Perl block of docs/perl.md, when it is replayed, then its output equals the text block after it.
    let page = std::fs::read_to_string(PAGE).expect("page");
    let blocks = pairs(&page);
    assert!(blocks.len() >= 53, "found {} blocks", blocks.len());
    if std::env::var("RICEMATH_PAGE_UPDATE").is_ok() {
        let lines: Vec<&str> = page.lines().collect();
        let mut out = String::new();
        let mut at = 0;
        for (code, _, from, to) in &blocks {
            for l in &lines[at..*from] {
                out.push_str(l);
                out.push('\n');
            }
            out.push_str(&render(code));
            at = *to;
        }
        for l in &lines[at..] {
            out.push_str(l);
            out.push('\n');
        }
        std::fs::write(PAGE, out).expect("write page");
        return;
    }
    for (code, expected, _, _) in &blocks {
        assert_eq!(&render(code), expected, "example:\n{code}");
    }
}

#[test]
fn every_function_has_a_section_with_an_example() {
    // Given the 67 functions, when the page is read, then each has a section and an f64 and f32 example call.
    let page = std::fs::read_to_string(PAGE).expect("page");
    assert_eq!(page.matches("\n### `").count(), 67);
    for block in page.split("\n### `").skip(1) {
        let name = block.split('`').next().expect("name");
        let listed = |f: &str, p: &str| {
            block.contains(&format!("printf \"{p}: %.6f\\n\", {f}("))
                || block.contains(&format!("printf \"{p}: %.6f\\n\", ({f}("))
        };
        assert!(listed(name, "f64"), "{name}");
        assert!(listed(&format!("{name}_f32"), "f32"), "{name}");
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(block.contains(part), "{name} lacks {part}");
        }
    }
}

#[test]
fn the_long_program_is_the_example_file() {
    // Given docs/perl.md and perl/examples/example.pl, when compared, then the page holds the file text.
    let page = std::fs::read_to_string(PAGE).expect("page");
    let script = std::fs::read_to_string("perl/examples/example.pl").expect("script");
    assert!(page.contains(&format!("```perl\n{script}```")));
}

#[test]
fn measured_section_comes_after_plain_usage() {
    // Given docs/perl.md, when its sections are ordered, then plain usage comes first and the page has no uncertainty term before the Measured inputs section.
    let page = std::fs::read_to_string(PAGE).expect("page");
    let at = |h: &str| page.find(h).unwrap_or_else(|| panic!("missing {h}"));
    let measured = at("\n## Measured inputs\n");
    assert!(at("\n## Quick start\n") < at("\n## Functions\n"));
    assert!(at("\n## Functions\n") < measured);
    assert!(measured < at("\n## Errors\n"));
    let before = &page[..measured];
    assert!(!before.contains("std_dev") && !before.to_lowercase().contains("uncertain"));
    let section = &page[measured..at("\n## Errors\n")];
    for word in [
        "independent",
        "gradient",
        "do not change",
        "near_limit",
        "unavailable",
    ] {
        assert!(section.contains(word), "section lacks {word}");
    }
}
