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

/// The 10 matrix entries: target, level.
const ENTRIES: [(&str, &str); 10] = [
    ("x86_64-unknown-linux-gnu", "baseline"),
    ("aarch64-unknown-linux-gnu", "baseline"),
    ("x86_64-apple-darwin", "baseline"),
    ("aarch64-apple-darwin", "baseline"),
    ("x86_64-pc-windows-msvc", "baseline"),
    ("aarch64-pc-windows-msvc", "baseline"),
    ("x86_64-unknown-linux-gnu", "x86-64-v3"),
    ("x86_64-unknown-linux-gnu", "x86-64-v4"),
    ("x86_64-pc-windows-msvc", "x86-64-v3"),
    ("x86_64-pc-windows-msvc", "x86-64-v4"),
];

/// Returns the (target, level) pairs of the matrix of the job `build`.
fn matrix(wf: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut target = None;
    for line in wf.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("- target: ").or_else(|| t.strip_prefix("target: ")) {
            target = Some(v.to_string());
        } else if let Some(v) = t.strip_prefix("level: ") {
            if let Some(tg) = target.take() {
                out.push((tg, v.to_string()));
            }
        }
    }
    out
}

/// Returns the problems of the matrix, the flags, the count and the archive table.
fn level_problems(wf: &str, doc: &str) -> Vec<String> {
    let mut p = Vec::new();
    let mut got = matrix(wf);
    let mut want: Vec<(String, String)> = ENTRIES
        .iter()
        .map(|(t, l)| ((*t).to_string(), (*l).to_string()))
        .collect();
    got.sort();
    want.sort();
    if got != want {
        p.push(format!("matrix is {got:?}"));
    }
    if !wf.contains("-C target-cpu=$LEVEL -C target-feature=-fma") || wf.contains("native") {
        p.push("RUSTFLAGS text is wrong".into());
    }
    if !wf.contains("-eq 10") || wf.contains("-eq 5") {
        p.push("archive count is not 10".into());
    }
    if !wf.contains("-arch=$arch -host_arch=$arch") || !wf.contains("VC.Tools.ARM64") {
        p.push("Windows architecture is not set from the target".into());
    }
    if !wf.contains("python/tests/test_replay.py") || !wf.contains("built and not run") {
        p.push("replay or not-run note missing".into());
    }
    if !doc.contains("| `ricemath-fluid-compressible-capi-<version>-<target>`")
        && !doc.contains("### Archive table")
    {
        p.push("docs/c-api.md lacks the archive table".into());
    }
    if let (Some(a), Some(b)) = (
        doc.find("-x86_64-unknown-linux-gnu` |"),
        doc.find("-x86-64-v3` |"),
    ) {
        if a > b {
            p.push("normal archive is not first in the table".into());
        }
    } else {
        p.push("archive table rows missing".into());
    }
    p
}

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
    p.extend(level_problems(wf, doc));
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

#[test]
fn nine_entries_are_detected() -> std::io::Result<()> {
    let wf = read(".github/workflows/c-release.yml")?;
    let bad = wf.replacen(
        "            level: x86-64-v4\n",
        "            level: x86-64-v3\n",
        1,
    );
    assert!(
        problems(&bad, &read("docs/c-api.md")?)
            .iter()
            .any(|s| s.contains("matrix"))
    );
    Ok(())
}
