//! Reads docs/number-forms/, which is not in the package: this test runs in the repository only.

#[test]
fn nozzle_classification_has_a_written_reason() {
    let list = include_str!("../docs/number-forms/nozzle.tsv");
    let row = list
        .lines()
        .find(|l| l.starts_with("nozzle_regime\t"))
        .unwrap();
    assert!(row.contains("uncertain: the result is a classification, not a real number"));
}
