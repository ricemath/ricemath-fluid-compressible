//! The verification ledger must retain an explicit disposition for every finding.

#[test]
fn every_finding_has_proof_or_a_specific_remaining_requirement() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("SKIPPED: docs/sverif folder is absent from the package");
        return;
    }
    let ledger = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    for id in [
        "F1", "F2", "F3", "F4", "F5", "D2.20", "D2.21", "D2.22", "D5.20", "D5.21", "D7.6",
    ] {
        assert!(
            ledger.lines().any(|line| line.starts_with("| ")
                && line.contains(id)
                && (line.contains("repaired") || line.contains("open:"))),
            "{id}: disposition and evidence or remaining requirement missing"
        );
    }
}
