//! Runs the self-test of the review gate scope (`tools/gate_scope.py --self-test`).
//! Passes with a message when python3 or the program is not there (the crate package has no tools/).

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Given no review base, invoking the selector leaves the merge gate whole.
#[test]
fn no_review_base_keeps_the_whole_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py"])
        .env_remove("SKYBUILD_REVIEW_BASE")
        .current_dir(root)
        .output()
    else {
        return;
    };
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(out.stdout.as_slice(), b"");
    assert_eq!(out.stderr.as_slice(), b"");
}
