//! Checks `.github/workflows/c-release.yml` and the "Prebuilt archives" section of `docs/c-api.md`.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> std::io::Result<String> {
    fs::read_to_string(root().join(rel))
}

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

/// Returns the problems found in the workflow text and the document text.
fn problems(wf: &str, doc: &str) -> Vec<String> {
    let mut p = Vec::new();
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !wf.contains(t) {
            p.push(format!("trigger {t} missing"));
        }
    }
    for (n, line) in wf.lines().enumerate() {
        if let Some(i) = line.find("uses: ") {
            let rest = &line[i + 6..];
            let sha_ok = rest.split_once('@').is_some_and(|(_, s)| {
                let h = s.split_whitespace().next().unwrap_or("");
                h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit())
            });
            if !sha_ok {
                p.push(format!("line {}: action not pinned to a 40-hex SHA", n + 1));
            }
        }
    }
    for t in TARGETS {
        if !wf.contains(t) {
            p.push(format!("target {t} missing"));
        }
    }
    if !wf.contains("SHA256SUMS.txt") || !wf.contains("sha256sum") {
        p.push("SHA256SUMS.txt is not generated".into());
    }
    match wf.split_once("\n  release:\n") {
        None => p.push("release job missing".into()),
        Some((_, job)) => {
            let cond = job
                .lines()
                .find(|l| l.trim_start().starts_with("if:"))
                .unwrap_or("");
            if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
                p.push("release job is not gated on a tag push".into());
            }
            if cond.contains("workflow_dispatch") {
                p.push("release job may run on workflow_dispatch".into());
            }
        }
    }
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-compressible/releases",
        "ricemath-fluid-compressible-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        if !doc.contains(t) {
            p.push(format!("docs/c-api.md lacks {t}"));
        }
    }
    p
}

#[test]
fn workflow_and_docs_are_correct() -> std::io::Result<()> {
    let p = problems(
        &read(".github/workflows/c-release.yml")?,
        &read("docs/c-api.md")?,
    );
    assert!(p.is_empty(), "{p:?}");
    Ok(())
}

#[test]
fn removed_pin_is_detected() -> std::io::Result<()> {
    let wf = read(".github/workflows/c-release.yml")?;
    let bad = wf.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v4",
        1,
    );
    assert!(
        problems(&bad, &read("docs/c-api.md")?)
            .iter()
            .any(|s| s.contains("not pinned"))
    );
    Ok(())
}

#[test]
fn dispatch_release_is_detected() -> std::io::Result<()> {
    let wf = read(".github/workflows/c-release.yml")?;
    let bad = wf.replace(
        "if: github.event_name == 'push' && (",
        "if: github.event_name == 'workflow_dispatch' || (",
    );
    assert!(
        problems(&bad, &read("docs/c-api.md")?)
            .iter()
            .any(|s| s.contains("release job"))
    );
    Ok(())
}
