//! Runs the Ada measured-overload check against `tests/data/uncertain_reference.tsv`.
//! The check program is built by `gprbuild -P `ada/examples/examples.gpr``; the test is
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
