//! Checks that every test file of `capi/tests/` runs in a platform job of `.github/workflows/release-ci.yml`
//! or is named in an `# exception:` line of that workflow with a reason.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the names (file stems) of the `.rs` files directly in `capi/tests/`, sorted.
fn capi_test_stems() -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(root().join("capi/tests"))
        .expect("capi/tests exists")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    out.sort();
    out
}

/// Returns the test files that are in neither place: no package-wide or named test invocation and no
/// `# exception: <name>:` line in it.
fn missing(workflow: &str, stems: &[String]) -> Vec<String> {
    let tokens: Vec<&str> = workflow.split_whitespace().collect();
    let runs = |name: &str| tokens.windows(2).any(|w| w[0] == "--test" && w[1] == name);
    let runs_all = workflow.lines().any(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.len() >= 6
            && matches!(words[0], "cargo" | "cross")
            && words[1] == "test"
            && words
                .windows(2)
                .any(|w| w[0] == "-p" && w[1] == "\"$LIB_CAPI_PACKAGE\"")
            && !words.contains(&"--test")
    });
    let excepted = |name: &str| {
        workflow.lines().any(|line| {
            line.trim()
                .strip_prefix(&format!("# exception: {name}:"))
                .is_some_and(|reason| !reason.trim().is_empty())
        })
    };
    stems
        .iter()
        .filter(|s| !runs_all && !runs(s) && !excepted(s))
        .cloned()
        .collect()
}

fn workflow() -> String {
    fs::read_to_string(root().join(".github/workflows/release-ci.yml")).expect("workflow exists")
}

/// Text of one workflow job, from its top-level key to the next top-level key.
fn job(workflow: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut inside = false;
    let mut text = String::new();
    for line in workflow.lines() {
        let top = line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':');
        if line == head {
            inside = true;
        } else if inside && (top || (!line.starts_with(' ') && !line.is_empty())) {
            break;
        }
        if inside {
            text.push_str(line);
            text.push('\n');
        }
    }
    assert!(!text.is_empty(), "job {name} missing");
    text
}

/// The native test line of the workflow before this change: four test files only.
const OLD_LINE: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test threads --test replay --test nozzle_pipeline --test pipe_flow";

#[test]
fn every_capi_test_file_runs_in_a_job_or_is_excepted() {
    // Given the test files of capi/tests/ and the workflow, when they are compared, then none is missing.
    let stems = capi_test_stems();
    assert!(
        stems.len() >= 12,
        "expected the capi test files, got {stems:?}"
    );
    assert_eq!(missing(&workflow(), &stems), Vec::<String>::new());
}

#[test]
fn platform_jobs_build_the_c_library_before_running_covered_tests() {
    // Given each platform job, when its C package tests run, then its library is built first.
    let wf = workflow();
    for name in ["native", "musl", "emulated"] {
        let text = job(&wf, name);
        let build = text
            .find("build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
            .expect("C library build");
        let test_pos = text
            .find("test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
            .expect("C package tests");
        assert!(build < test_pos, "{name}: build must precede tests");
        let command = text[test_pos..].lines().next().unwrap_or_default();
        if name == "emulated" {
            for exception in [
                "c_page_examples",
                "uncertain_abi",
                "uncertain_calls",
                "uncertain_release",
            ] {
                assert!(
                    text.contains(&format!("# exception: {exception}:")),
                    "{name}: missing reason for {exception}"
                );
                assert!(
                    !command.contains(&format!("--test {exception}")),
                    "{name}: excepted target {exception} is still selected"
                );
            }
            for included in [
                "threads",
                "replay",
                "nozzle_pipeline",
                "pipe_flow",
                "c_release_workflow",
                "release_ci_unpacked_package",
                "uncertain_x28",
                "x28",
            ] {
                assert!(
                    command.contains(&format!("--test {included}")),
                    "{name}: missing {included}"
                );
            }
        } else {
            assert!(
                !command.contains("--test "),
                "{name}: test command must include every target"
            );
        }
    }
}

#[test]
fn old_workflow_line_leaves_test_files_out() {
    // Given the workflow line before this change, when it is compared with the test files, then the
    // files it left out are reported (this is the failure the check guards against).
    let stems = capi_test_stems();
    let left_out = missing(OLD_LINE, &stems);
    for name in ["uncertain_abi", "uncertain_calls", "uncertain_x28", "x28"] {
        assert!(
            left_out.iter().any(|s| s == name),
            "{name} not reported: {left_out:?}"
        );
    }
    assert!(!left_out.iter().any(|s| s == "threads"));
}

#[test]
fn new_test_file_in_neither_place_is_a_fault() {
    // Given the old filtered command and a new file, when they are compared, then it is reported.
    let mut stems = capi_test_stems();
    stems.push("brand_new_probe".into());
    let left_out = missing(OLD_LINE, &stems);
    assert!(left_out.iter().any(|name| name == "brand_new_probe"));
}

#[test]
fn exception_line_with_reason_clears_a_test_file() {
    // Given an exception line with a reason, when the file is compared, then it is not reported.
    let wf =
        format!("{OLD_LINE}\n# exception: uncertain_abi: needs a C compiler this job lacks.\n");
    let stems = vec!["uncertain_abi".to_string()];
    assert_eq!(missing(&wf, &stems), Vec::<String>::new());
}
