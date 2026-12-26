//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each job.

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    fs::read_to_string(path).expect("release-ci.yml is readable")
}

/// Text of one job: from its `  name:` line to the next job or the end.
fn job<'a>(wf: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = wf.find(&head).unwrap_or_else(|| panic!("job {name} missing")) + 1;
    let rest = &wf[start..];
    let end = rest[head.len()..]
        .find("\n  ")
        .and_then(|_| {
            rest[head.len()..]
                .lines()
                .scan(head.len(), |at, l| {
                    let here = *at;
                    *at += l.len() + 1;
                    Some((here, l))
                })
                .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
                .map(|(i, _)| i)
        })
        .unwrap_or(rest.len() - head.len());
    &rest[..head.len() + end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let wf = workflow();
    for name in ["native", "musl", "emulated"] {
        let text = job(&wf, name);
        assert!(text.contains("cargo package --no-verify --allow-dirty --locked"), "{name}");
        assert!(text.contains("tar -xzf"), "{name}: the package is unpacked");
        assert!(text.contains("package-test"), "{name}: separate target folder");
        let tests_there = text.contains("cargo test --release)") || text.contains("cross test --release --target");
        assert!(tests_there, "{name}: tests run in the unpacked folder");
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let wf = workflow();
    for name in ["native", "musl"] {
        assert!(job(&wf, name).contains("expected exactly one .crate file"), "{name}");
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let text = workflow();
    let native = job(&text, "native");
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("RUNNER_OS\" = Windows"));
}
