//! Checks the section order and the statements of the measured-input part of docs/matlab.md.

const PAGE: &str = "docs/matlab.md";

fn page() -> String {
    std::fs::read_to_string(PAGE).expect("docs/matlab.md exists")
}

#[test]
fn plain_usage_comes_first_and_the_measured_section_follows() {
    // Given the page, when its sections are listed, then plain usage precedes the measured section.
    let text = page();
    let quick = text.find("## Quick start").expect("quick start");
    let functions = text.find("## Functions").expect("functions");
    let measured = text.find("## Measured inputs").expect("measured inputs");
    let errors = text.find("\n## Errors").expect("errors");
    assert!(quick < functions && functions < measured && measured < errors);
    let plain = &text[..measured];
    for word in ["std_dev", "gradient", "near_limit", "Uncertain"] {
        assert!(!plain.contains(word), "plain part uses the word {word}");
    }
}

#[test]
fn measured_section_pairs_calls_and_states_the_rules() {
    // Given the measured section, when it is read, then it holds the plain and measured call,
    // the rules, the correlated variance and the limit of double handles.
    let text = page();
    let start = text.find("## Measured inputs").expect("measured inputs");
    let end = text[start..].find("\n## Errors").expect("errors") + start;
    let sec = &text[start..end];
    for need in [
        "Plain call:",
        "Equivalent measured call:",
        "Plain calls do not change",
        "inputs are independent",
        "2*rho*g(1)*g(2)*sa*sb",
        "ricemath:fluidcompressible:near_limit",
        "unavailable",
        "RiceMath Uncertain handle that is stored in a plain `double` cannot be recognized",
    ] {
        assert!(sec.contains(need), "missing: {need}");
    }
    let plain_at = sec.find("Plain call:").unwrap();
    let measured_at = sec.find("Equivalent measured call:").unwrap();
    assert!(plain_at < measured_at);
}
