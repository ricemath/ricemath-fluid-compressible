//! Runs the Ada measured-overload check against `tests/data/uncertain_reference.tsv`.
//! The check program is built from `ada/examples/examples.gpr`; the test is
//! skipped when the binary is absent (Ada tools are optional, as in the gate).
/// Helper that checks whether a program starts.
pub mod tool_present;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use tool_present::tool_present;

/// Both tests may run in parallel; only one may run gprbuild into target/ada at a time.
static BUILD_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn ada_measured_matches_reference_table() {
    let bin = Path::new("target/ada/bin/check_measured");
    if !bin.exists() && !build_examples_or_skip(bin) {
        return;
    }
    let out = Command::new(bin)
        .arg("tests/data/uncertain_reference.tsv")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("0 failures"), "{text}");
}

#[test]
fn ada_measured_more_matches_reference_table() {
    let bin = Path::new("target/ada/bin/check_measured_more");
    if !bin.exists() && !build_examples_or_skip(bin) {
        return;
    }
    let out = Command::new(bin)
        .arg("tests/data/uncertain_reference.tsv")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("0 failures"), "{text}");
}

fn build_examples_or_skip(bin: &Path) -> bool {
    if !tool_present("gprbuild", "--version") {
        eprintln!("SKIPPED: gprbuild is not installed");
        return false;
    }
    let _guard = BUILD_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if bin.exists() {
        return true;
    }
    let status = Command::new("nice")
        .args([
            "-n",
            "10",
            "gprbuild",
            "-p",
            "-j2",
            "-P",
            "ada/examples/examples.gpr",
        ])
        .status()
        .expect("start gprbuild");
    assert!(status.success(), "gprbuild for measured Ada checks failed");
    assert!(bin.exists(), "gprbuild did not create {}", bin.display());
    true
}

#[test]
fn ada_coverage_check_self_test_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain_coverage.py", "--self-test"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ada_no_form_is_missing() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the real capi/include/ and ada/, When the coverage check runs,
    // Then it exits 0 and prints no name.
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain_coverage.py"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    // Every C function has an Ada measured form: no name may be listed.
    assert!(text.trim().is_empty(), "{text}");
}

#[test]
fn ada_coverage_check_reports_only_missing_names() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the real tree, When the check runs, Then stdout holds names only and the exit code
    // is zero exactly when no name is listed.
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain_coverage.py"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.success(), text.trim().is_empty(), "{text}");
}

#[test]
fn ada_exception_without_valid_reason_is_refused() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given an exception with an empty reason or "Not written yet",
    // When the coverage check runs, Then it exits non-zero and prints the name.
    for entry in ["zed=", "zed=Not written yet"] {
        let out = Command::new("python3")
            .args([
                "-I",
                "tools/check_ada_uncertain_coverage.py",
                "--except",
                entry,
            ])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(!out.status.success(), "{entry}: {text}");
        assert_eq!(text.trim(), "zed", "{entry}");
    }
}

#[test]
fn ada_exception_with_reason_is_not_reported() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I",
            "tools/check_ada_uncertain_coverage.py",
            "--headers",
            "capi/include",
            "--ada",
            "tests",
            "--except",
            "zed=has no scalar form",
        ])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.lines().any(|l| l == "zed"), "{text}");
}
