//! Checks that every step of `.github/workflows/wheels.yml` that runs `maturin build` stages the licence
//! files of the repository root first, and that the same step checks its wheels with
//! `tools/python/check_wheel_licences.py` after the build. The source package job stages nothing.
//! The gate calls the same two scripts around its own `maturin build`.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn workflow() -> String {
    fs::read_to_string(root().join(".github/workflows/wheels.yml")).expect("wheels.yml exists")
}

/// Splits the workflow text into its steps: each step starts at a line `      - ` (six spaces).
fn steps(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(String::new());
        }
        let last = out.last_mut().expect("a step is open");
        last.push_str(line);
        last.push('\n');
    }
    out
}

/// Returns the name of each step of the file that is a maturin build without a stage call first, or
/// without a licence check after the build. An empty list means every build step is right.
fn refusals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for step in steps(text) {
        let Some(build) = step.find("maturin build") else {
            continue;
        };
        let title = step.lines().next().unwrap_or("").trim().to_string();
        let staged_before = step.find(STAGE).is_some_and(|at| at < build);
        if !staged_before {
            out.push(format!(
                "no call of {STAGE} before maturin build in: {title}"
            ));
        }
        let checked_after = step[build..].contains(CHECK);
        if !checked_after {
            out.push(format!(
                "no call of {CHECK} after maturin build in: {title}"
            ));
        }
    }
    out
}

#[test]
fn every_maturin_build_step_stages_and_checks_the_licences() {
    let problems = refusals(&workflow());
    assert!(problems.is_empty(), "wheels.yml: {problems:?}");
}

#[test]
fn the_build_steps_are_the_linux_mac_windows_and_free_threaded_ones() {
    let text = workflow();
    let builds = steps(&text)
        .iter()
        .filter(|s| s.contains("maturin build"))
        .count();
    assert_eq!(
        builds, 3,
        "expected the image, macOS/Windows and free-threaded build steps and nothing else"
    );
}

#[test]
fn the_source_package_job_does_not_stage() {
    let text = workflow();
    let source = steps(&text)
        .into_iter()
        .find(|s| s.contains("Build the source package"))
        .expect("source package step exists");
    assert!(
        !source.contains(STAGE),
        "the source package step must not stage the licences"
    );
}

#[test]
fn a_changed_copy_of_the_text_is_refused() {
    let text = workflow();
    assert_eq!(refusals(&text), Vec::<String>::new());

    // The stage call removed from the free-threaded step: the test must refuse it.
    let without_stage = text.replacen(
        "          bash tools/python/stage_licences.sh\n          (cd python && python -m maturin build --release --locked --no-default-features",
        "          (cd python && python -m maturin build --release --locked --no-default-features",
        1,
    );
    assert_ne!(without_stage, text, "the edit must change the text");
    let problems = refusals(&without_stage);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("no call of"), "{problems:?}");

    // The check call removed from the macOS/Windows step: the test must refuse it.
    let without_check = text.replacen(
        "          python tools/python/check_wheel_licences.py wheelhouse\n",
        "",
        1,
    );
    assert_ne!(without_check, text, "the edit must change the text");
    let problems = refusals(&without_check);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains(CHECK), "{problems:?}");
}
