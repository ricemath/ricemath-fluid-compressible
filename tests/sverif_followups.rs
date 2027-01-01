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
        "F1", "F2", "F3", "F4", "F5", "D1.19", "D1.20", "D1.21", "D1.22", "D1.23", "D1.24",
        "D1.25", "D1.26", "D1.27", "D1.28", "D1.29", "D2.18", "D2.19", "D2.20", "D2.21", "D2.22",
        "D2.23", "D3.17", "D3.18", "D3.19", "D3.20", "D3.21", "D3.22", "D4.20", "D4.21", "D4.22",
        "D4.23", "D4.24", "D4.25", "D5.20", "D5.21", "D7.6",
    ] {
        assert!(
            ledger.lines().any(|line| line.starts_with("| ")
                && line.contains(id)
                && (line.contains("repaired") || line.contains("open:"))),
            "{id}: disposition and evidence or remaining requirement missing"
        );
    }
}
