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
fn readme_languages_line_and_description_come_before_install() {
    // Given the README, when its start is read, then the Languages line and a plain description come before Install.
    let install = heading_position("## Install").expect("## Install");
    let start = &README[..install];
    let languages = start.find("**Languages:** ").expect("Languages line");
    let description = start
        .find("This library does the arithmetic of gas flow")
        .expect("plain description");
    assert!(languages < description);
    assert_eq!(
        README
            .lines()
            .nth(2)
            .map(|line| line.starts_with("**Languages:** ")),
        Some(true)
    );
    assert!(start.contains("calculates one-dimensional compressible flow"));
}

#[test]
fn readme_sections_follow_the_requested_order() {
    // Given the README, when the headings are read, then the sections appear in the requested order.
    let headings: Vec<_> = README
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Numbers with an uncertainty (optional)",
            "## Sources",
            "## Release notes",
            "## Help",
        ]
    );
}

#[test]
fn readme_install_section_has_cargo_add_and_import() {
    // Given the README, when the Install section is read, then it has the command and the import line.
    let install = heading_position("## Install").expect("## Install");
    let quick = heading_position("## Quick start").expect("## Quick start");
    let section = &README[install..quick];
    assert!(section.contains("cargo add ricemath-fluid-compressible"));
    assert!(section.contains("use ricemath_fluid_compressible::isentropic_pressure_ratio;"));
    assert!(section.contains("Rust 1.85"));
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
        "PLAN.md",
        "fixture",
        "mutants",
        "route O",
        "route X",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let notes = heading_position("## Release notes").expect("## Release notes");
    let help = heading_position("## Help").expect("## Help");
    let section = &README[notes..help];
    assert!(section.contains("### 0.1.2 (2026-12-14)"));
    assert!(section.contains("### 0.1.1 (2026-12-08)"));
    assert!(section.contains("### 0.1.0 (2026-12-08)"));
    assert!(section.find("### Unreleased") < section.find("### 0.1.1"));
    assert!(section.find("### 0.1.2") < section.find("### 0.1.1"));
    assert!(section.contains("/CHANGELOG.md"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT"));
    assert!(README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when each link is read, then it is an https link or a link to a heading.
    for rest in README.split("](").skip(1) {
        let link = rest.split(')').next().unwrap_or_default();
        assert!(
            link.starts_with("https://") || link.starts_with('#'),
            "relative link {link}"
        );
    }
}

#[test]
fn readme_function_sections_have_every_part() {
    // Given each function section, when its parts are listed, then each part is there in order.
    // The uncertain forms have a shorter section of their own.
    let sections: Vec<_> = README
        .split("\n### `")
        .skip(1)
        .filter(|s| {
            let name = s.split('`').next().unwrap_or_default();
            !(name.ends_with("_u") || name.ends_with("_propagate"))
        })
        .collect();
    assert_eq!(sections.len(), 59);
    for section in sections {
        let name = section.split('`').next().unwrap_or_default();
        let mut at = 0;
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            let found = section[at..]
                .find(part)
                .unwrap_or_else(|| panic!("{name}: no {part}"));
            at += found;
        }
        // The inputs are "None." or one list item with a type and a unit for each input.
        let inputs = section
            .split_once("**Inputs:**")
            .and_then(|(_, rest)| rest.split_once("**Result:**"))
            .map(|(inputs, _)| inputs.trim())
            .unwrap_or_default();
        assert!(
            inputs == "None."
                || (!inputs.is_empty()
                    && inputs
                        .lines()
                        .all(|line| line.starts_with("- `") && line.contains("): "))),
            "{name}: bad inputs {inputs}"
        );
    }
}

#[test]
fn readme_fits_a_narrow_column() {
    // Given the README, when its tables and Rust blocks are measured, then they fit the column.
    let mut language = None;
    for line in README.lines() {
        if let Some(fence) = line.strip_prefix("```") {
            language = language.map_or(Some(fence), |_| None);
        } else if language == Some("rust") {
            assert!(line.chars().count() <= 72, "long Rust line: {line}");
        } else if language.is_none() && line.starts_with('|') {
            assert!(line.matches(" | ").count() < 3, "wide table: {line}");
        }
    }
}
