//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Returns the byte position of a heading line, or `None` when the heading does not exist.
fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.lines() {
        if line == heading {
            return Some(offset);
        }
        offset += line.len() + 1;
    }
    None
}

#[test]
fn readme_first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-compressible"));
}

#[test]
fn readme_intro_describes_the_calculation() {
    // Given the README, when the first paragraph is read, then it says what the crate calculates.
    let intro = README
        .lines()
        .skip(2)
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(intro.contains("calculates"), "{intro}");
    assert!(intro.contains("compressible flow"), "{intro}");
}

#[test]
fn readme_install_example_and_citations_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations are in order.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install must come before Example");
    assert!(
        example < citations,
        "Example must come before Citations and licence"
    );
    if let Some(other) = heading_position("## Other languages") {
        assert!(example < other, "Other languages must come after Example");
    }
}

#[test]
fn readme_install_section_has_cargo_add() {
    // Given the README, when the Install section is read, then it has the cargo add command.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    assert!(README[install..example].contains("cargo add ricemath-fluid-compressible"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about the work on the repository is found.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given the README, when Other languages is read, then each language has a header, status and link.
    let start = heading_position("## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = &section[..section[3..]
        .find("\n## ")
        .map_or(section.len(), |end| end + 3)];
    let expected = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let headers: Vec<_> = section
        .lines()
        .filter(|line| line.starts_with("### "))
        .collect();
    assert_eq!(headers, expected.map(|(header, _)| header));
    let blocks: Vec<_> = section.split("\n### ").skip(1).collect();
    for ((header, document), block) in expected.iter().zip(blocks) {
        let status = block
            .lines()
            .find_map(|line| line.strip_prefix("Status: "))
            .unwrap_or_else(|| panic!("{header} has no status"));
        assert!(
            status.starts_with("complete, not yet published.")
                || status.starts_with("complete, published on npm.")
                || status.starts_with("partial."),
            "{header}: {status}"
        );
        assert!(
            block.contains(&format!("[{document}]({document})")),
            "{header}"
        );
    }
}
