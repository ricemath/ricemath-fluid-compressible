//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each job.

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => panic!("release-ci.yml is not readable at {}: {e}", path.display()),
    }
}

/// Text of one job: from its `  name:` line to the next line with a two-space indent.
fn job(wf: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut out = String::new();
    let mut inside = false;
    for line in wf.lines() {
        let top = line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':');
        if line == head {
            inside = true;
        } else if inside && (top || (!line.starts_with(' ') && !line.is_empty())) {
            break;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(!out.is_empty(), "job {name} missing");
    out
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let wf = workflow();
    for name in ["native", "musl", "emulated"] {
        let text = job(&wf, name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}: the package is unpacked");
        assert!(
            text.contains("package-test"),
            "{name}: separate target folder"
        );
        let tests_there = text.contains("cargo test --release)")
            || text.contains("cross test --release --target");
        assert!(tests_there, "{name}: tests run in the unpacked folder");
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let wf = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&wf, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let text = workflow();
    let native = job(&text, "native");
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("RUNNER_OS\" = Windows"));
}
