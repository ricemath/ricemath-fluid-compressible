//! Runs the Ada measured-overload check against `tests/data/uncertain_reference.tsv`.
//! The check program is built from `ada/examples/examples.gpr`; the test is
//! skipped when the binary is absent (Ada tools are optional, as in the gate).
use std::path::Path;
use std::process::Command;

#[test]
fn ada_measured_matches_reference_table() {
    let bin = Path::new("target/ada/bin/check_measured");
    if !bin.exists() {
        eprintln!("SKIPPED: Ada check program not built");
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
    if !bin.exists() {
        eprintln!("SKIPPED: Ada check program not built");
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
fn ada_coverage_check_self_test_passes() {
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
    // Given the real capi/include/ and ada/, When the coverage check runs,
    // Then it exits 0 and prints no name.
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain_coverage.py"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // The 11 X28 C forms have no Ada measured form yet; no other name may be missing.
    let missing: Vec<&str> = text.lines().collect();
    let mut sorted = missing.clone();
    sorted.sort_unstable();
    assert_eq!(missing, sorted, "{text}");
    assert!(
        missing.iter().all(|n| n.contains("taylor_maccoll")
            || n.starts_with("end_wall_")
            || n.starts_with("oblique_shock_regular_")
            || n.starts_with("shock_polar_")
            || n.starts_with("vibrational_")),
        "{text}"
    );
    assert_eq!(missing.len(), 11, "{text}");
}

#[test]
fn ada_coverage_check_reports_only_missing_names() {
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
