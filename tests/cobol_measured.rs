//! COBOL measured calls: the copybook `cobol/copy/RMCOMPU.cpy` covers every double `_u`
//! function of the C header, and the example `cobol/example/measured.cob` (when `cobc` and
//! the C library are present) checks values, correlation, errors and notes.
/// Helper that checks whether a program starts.
pub mod tool_present;
use std::path::Path;
use std::process::Command;
use tool_present::tool_present;

fn header_functions() -> Vec<String> {
    let h = std::fs::read_to_string("capi/include/ricemath_fluid_compressible_uncertain_calls.h")
        .unwrap();
    let mut out = Vec::new();
    for line in h.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_comp_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if let Some(n) = name.strip_suffix("_u") {
            if !n.ends_with("_f32") {
                out.push(n.to_string());
            }
        }
    }
    out
}

#[test]
fn copybook_covers_every_c_measured_function() {
    let funcs = header_functions();
    assert_eq!(funcs.len(), 50);
    let cpy = std::fs::read_to_string("cobol/copy/RMCOMPU.cpy").unwrap();
    let scope = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    for f in &funcs {
        let cname = format!("RM-{}-U", f.to_uppercase().replace('_', "-"));
        let want = format!("78 {cname} VALUE \"rm_comp_{f}_propagate\".");
        assert!(cpy.contains(&want), "missing {cname}");
        assert!(
            scope.contains(&format!("| `{f}` | In scope |")),
            "{f} not in scope"
        );
    }
}

#[test]
fn copybook_is_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = Command::new("python3")
        .args(["-I", "tools/gen_cobol_measured.py", "--check"])
        .status()
        .unwrap();
    assert!(st.success(), "run python3 tools/gen_cobol_measured.py");
}

#[test]
fn cobol_measured_example_checks_notes() {
    let lib = Path::new("target/release/libricemath_fluid_compressible_capi.so");
    let have_cobc = tool_present("cobc", "--version");
    if !have_cobc || !lib.exists() {
        eprintln!("SKIPPED: cobc or the C library is not present");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rm_cobol_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("measured");
    let build = Command::new("cobc")
        .args([
            "-x",
            "-free",
            "-I",
            "cobol/copy",
            "cobol/example/measured.cob",
            "-o",
        ])
        .arg(&bin)
        .args(["-L", "target/release", "-lricemath_fluid_compressible_capi"])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let out = Command::new(&bin)
        .env("LD_LIBRARY_PATH", "target/release")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("measured: ok"), "{text}");
    assert!(text.contains("near_limit"), "{text}");
    assert!(text.contains("field std_dev"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
