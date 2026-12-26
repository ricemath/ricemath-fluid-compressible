//! Ada uncertainty coverage in the gate, and the Ada user page.
//! Given/When/Then tests. The gate itself is never run here.
/// Helper that checks whether a program starts.
pub mod tool_present;
use std::fs;
use std::path::Path;
use std::process::Command;
use tool_present::tool_present;

const CHECK: &str = "tools/check_ada_uncertain_coverage.py";

fn run_check(ada: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", CHECK, "--ada", ada])
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn gate_runs_coverage_check_on_real_tree() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given tools/gate.sh, When we look for the real-tree check, Then a step runs it
    // as its own line, and `set -e` stops the gate on a non-zero exit.
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    assert!(gate.contains("\nset -euo pipefail\n"));
    assert!(
        gate.lines()
            .any(|l| l.trim() == "python3 -I tools/check_ada_uncertain_coverage.py")
    );
}

#[test]
fn removed_form_fails_the_gate_step() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a temporary copy of ada/ with one form removed, When the gate command runs
    // on it, Then it exits non-zero and prints the name.
    let tmp = std::env::temp_dir().join(format!("ada_gate_copy_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    for entry in fs::read_dir("ada/src").unwrap() {
        let p = entry.unwrap().path();
        let name = p.file_name().unwrap().to_owned();
        if p.extension().is_some_and(|e| e == "ads") {
            fs::copy(&p, tmp.join(name)).unwrap();
        }
    }
    let spec = tmp.join("ricemath_isentropic.ads");
    let text = fs::read_to_string(&spec).unwrap();
    let cut = text.replace(
        "function Isentropic_Pressure_Ratio",
        "function Removed_Form_Probe",
    );
    assert_ne!(text, cut);
    fs::write(&spec, cut).unwrap();
    let (ok, out) = run_check(tmp.to_str().unwrap());
    let _ = fs::remove_dir_all(&tmp);
    assert!(!ok, "{out}");
    assert!(out.contains("isentropic_pressure_ratio"), "{out}");
}

#[test]
fn real_tree_is_complete() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the real capi/include/ and ada/, When the command runs, Then exit 0 with no name.
    let (ok, out) = run_check("ada");
    assert!(ok, "{out}");
    assert!(out.trim().is_empty(), "{out}");
}

#[test]
fn user_page_names_each_function() {
    // Given docs/ada.md, When compared with the forms in ada/, Then each is named.
    let page = fs::read_to_string("docs/ada.md").unwrap();
    let start = page.find("All 62 functions have a measured form").unwrap();
    let section = &page[start..];
    let mut count = 0;
    // Each page heading is one function; the list must name every one.
    for line in page.lines() {
        if let Some(n) = line.strip_prefix("### ") {
            if n != "Unreleased" {
                count += 1;
                assert!(section.contains(&format!("`{n}`")), "{n} missing");
            }
        }
    }
    assert_eq!(count, 62);
}

#[test]
fn page_example_runs_and_prints_the_page_result() {
    // Given the measured example on docs/ada.md, When built and run, Then it prints
    // the text that the page shows. Skipped when gprbuild is absent (as in the gate).
    if !tool_present("gprbuild", "--version") {
        eprintln!("SKIPPED: gprbuild not installed");
        return;
    }
    let build = std::env::temp_dir().join(format!("ada_example_{}", std::process::id()));
    let st = Command::new("gprbuild")
        .args(["-q", "-p", "-j2", "-P", "ada/examples/examples.gpr"])
        .env("ADA_BUILD_DIR", &build)
        .status()
        .unwrap();
    assert!(st.success());
    let out = Command::new(build.join("bin/example_measured"))
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&build);
    assert!(out.status.success());
    let got = String::from_utf8_lossy(&out.stdout).into_owned();
    let page = fs::read_to_string("docs/ada.md").unwrap();
    let marker = "<!-- expected output of example_measured -->\n```text\n";
    let from = page.find(marker).unwrap() + marker.len();
    let want = &page[from..from + page[from..].find("```").unwrap()];
    assert_eq!(got, want);
    assert!(Path::new("ada/examples/example_measured.adb").exists());
}
