//! Coverage of `docs/validation-report.json`: each function that has a section in
//! `docs/pages/functions.md` is in the report or in `NOT_IN_REPORT` with a reason.
//! The uncertain forms (`_u`, `_propagate`) are sections of their plain function and are not listed.

use std::collections::BTreeSet;

/// Functions with no reference rows: not in the report, so no page calls them checked against
/// reference values. An "open fault" entry would also go here, with its numbers.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "mass_flow",
        "no reference rows: tests/nozzle.rs checks it only through its invalid-input names and as part of the choked and discharge flows",
    ),
    (
        "thrust",
        "no reference rows: one analytic identity thrust = p0 * A * Cf at one point in tests/nozzle.rs",
    ),
    (
        "isothermal_choke_pressure_ratio",
        "no reference rows: tests/pipe_flow.rs checks it only by a property (the root solves its own equation)",
    ),
    (
        "volumetric_flow_at_reference",
        "no reference rows: tests/pipe_flow.rs checks it only against the ideal-gas formula at one point",
    ),
    (
        "batch_kernel",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "compression_power",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "compression_power_mass",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "isentropic_efficiency_from_polytropic",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "isentropic_t_rise_compression",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "isentropic_work_compression",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "isothermal_work_compression",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_diameter",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_flow",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_flow_all",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_flow_budget",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_inlet_pressure",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_length",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "pipeline_outlet_pressure",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "polytropic_efficiency_from_exponent",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "polytropic_efficiency_from_isentropic",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
    (
        "polytropic_exponent",
        "not replayed in the report: its reference rows (tests/pipeline.rs, tests/compression.rs, tests/batch.rs) are not read by examples/validation_report.rs yet; no page calls it checked in the report",
    ),
];

fn documented() -> BTreeSet<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| !n.ends_with("_u") && !n.ends_with("_propagate"))
        .map(String::from)
        .collect()
}

fn reported() -> BTreeSet<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.strip_prefix("{\"name\":\""))
        .filter_map(|l| l.split('"').next())
        .map(String::from)
        .collect()
}

#[test]
fn each_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let report = reported();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|&(n, _)| n).collect();
    let missing: Vec<String> = documented()
        .into_iter()
        .filter(|n| !report.contains(n) && !listed.contains(n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "in neither the report nor NOT_IN_REPORT: {missing:?}"
    );
}

#[test]
fn a_listed_function_is_not_in_the_report_and_has_a_reason() {
    let report = reported();
    let docs = documented();
    for &(name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(docs.contains(name), "{name} has no section in functions.md");
        assert!(reason.len() > 10, "{name} needs a reason");
    }
}

#[test]
fn each_report_entry_has_both_types_and_rows() {
    let text = include_str!("../docs/validation-report.json");
    let entries = text.lines().filter(|l| l.starts_with('{')).count();
    assert_eq!(
        entries,
        reported().len() * 2,
        "one f64 and one f32 entry for each name"
    );
    assert!(
        text.lines()
            .filter(|l| l.starts_with('{'))
            .all(|l| !l.contains("\"rows\":0,"))
    );
}

#[test]
fn no_page_gives_a_count_of_report_functions() {
    let pages = [
        ("README.md", include_str!("../README.md")),
        ("docs/matlab.md", include_str!("../docs/matlab.md")),
        ("docs/perl.md", include_str!("../docs/perl.md")),
        ("wasm/js/README.md", include_str!("../wasm/js/README.md")),
    ];
    for (file, text) in pages {
        for sentence in text
            .split(". ")
            .filter(|s| s.to_lowercase().contains("validation report"))
        {
            let words: Vec<&str> = sentence.split_whitespace().collect();
            for pair in words.windows(2) {
                let number = pair[0].trim_matches(|c: char| !c.is_ascii_digit());
                let counts = !number.is_empty() && number.chars().all(|c| c.is_ascii_digit());
                assert!(
                    !(counts && pair[1].starts_with("function")),
                    "{file}: a count of functions beside the validation report: {sentence}"
                );
            }
        }
    }
}
