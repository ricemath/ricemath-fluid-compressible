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
fn ada_first_half_of_forms_is_not_missing() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain_coverage.py"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let missing: Vec<&str> = text.lines().collect();
    // First half (round up) of the 46 names missing before this task, in alphabetical order, plus the
    // 11 X28 names whose C forms exist and whose Ada forms are not written yet.
    assert_eq!(missing.len(), 23 + 11, "{text}");
    let mut sorted = missing.clone();
    sorted.sort_unstable();
    assert_eq!(missing, sorted);
    assert!(
        missing
            .iter()
            .find(|n| !n.contains("taylor_maccoll")
                && !n.starts_with("end_wall_")
                && !n.starts_with("oblique_shock_regular_")
                && !n.starts_with("shock_polar_")
                && !n.starts_with("vibrational_"))
            .is_some_and(|n| (**n)
                .cmp("normal_shock_mach_from_total_pressure_ratio")
                .is_gt()),
        "{text}"
    );
}
