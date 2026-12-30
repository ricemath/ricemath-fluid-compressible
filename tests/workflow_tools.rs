//! Checks the release workflows for faults that failed on the hosted runners: a `LIB_` name that nothing
//! defines, `cpanm` or `pytest` that no earlier step installs, and Java tools with no setup-java step.
//! The unpacked crate file has no `.github/`; then the test prints a message and passes.

use std::fs;
use std::path::PathBuf;

/// Splits a workflow into `(job name, job text)` pairs. A job starts at a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn words(line: &str) -> Vec<&str> {
    line.split(|c: char| c.is_whitespace() || "\"'();|&".contains(c))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Names of `LIB_` variables that are used but not defined (as an `env:` key or in a `GITHUB_ENV` line).
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    for tok in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if tok.starts_with("LIB_") && tok.len() > 4 && !used.iter().any(|u| u == tok) {
            used.push(tok.to_string());
        }
    }
    used.into_iter()
        .filter(|name| {
            !text.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with(&format!("{name}:"))
                    || t.contains(&format!("echo \"{name}="))
                    || t.starts_with(&format!("{name}="))
            })
        })
        .collect()
}

/// Returns the line index of the first line of `job` that runs `tool` as a command word.
fn first_use(job: &str, tool: &str) -> Option<usize> {
    job.lines().position(|l| {
        let t = l.trim_start();
        let w = words(t);
        !t.starts_with('#')
            && !t.starts_with("- name:")
            && !(w.contains(&"install") && w.contains(&tool))
            && !(w.contains(&"apt-get") && w.contains(&"install"))
            && w.iter().any(|x| *x == tool)
    })
}

/// Returns problems of one job: each is a short message.
fn job_problems(name: &str, job: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let lines: Vec<&str> = job.lines().collect();
    let before = |idx: usize, pred: &dyn Fn(&str) -> bool| lines[..idx].iter().any(|l| pred(l));
    if let Some(i) = first_use(job, "cpanm") {
        let installed = before(i, &|l| {
            l.contains("apt-get install") && l.contains("cpanminus")
        });
        let env = lines
            .iter()
            .any(|l| l.contains("PERL5LIB") && l.contains("GITHUB_ENV"));
        if !installed || !env {
            bad.push(format!(
                "{name}: cpanm needs an earlier install step and PERL5LIB in GITHUB_ENV"
            ));
        }
    }
    if let Some(i) = first_use(job, "pytest") {
        let installed = before(i, &|l| {
            l.contains("pip install") && words(l).contains(&"pytest")
        });
        if !installed {
            bad.push(format!("{name}: pytest has no earlier pip install step"));
        }
    }
    let java_use = ["javac", "java", "mvn"]
        .iter()
        .filter_map(|t| first_use(job, t))
        .min();
    if let Some(i) = java_use {
        let setup = before(i, &|l| l.contains("actions/setup-java@"));
        if !setup {
            bad.push(format!(
                "{name}: javac, java or mvn has no earlier setup-java step"
            ));
        }
    }
    bad
}

fn problems(file: &str, text: &str) -> Vec<String> {
    let mut bad: Vec<String> = undefined_lib_names(text)
        .into_iter()
        .map(|n| format!("{file}: {n} is not defined"))
        .collect();
    for (name, job) in jobs(text) {
        bad.extend(job_problems(&format!("{file}:{name}"), &job));
    }
    bad
}

#[test]
fn workflows_install_what_they_call() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows here (unpacked crate file); skipped");
        return;
    }
    let mut bad = Vec::new();
    let mut count = 0;
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|x| x == "yml") {
            let text = fs::read_to_string(&path).expect("read workflow");
            bad.extend(problems(
                &path.file_name().unwrap().to_string_lossy(),
                &text,
            ));
            count += 1;
        }
    }
    assert!(count > 0, "no workflow files found");
    assert!(bad.is_empty(), "workflow faults:\n{}", bad.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let bad = problems("t.yml", text);
    assert_eq!(bad, vec!["t.yml: LIB_B is not defined".to_string()]);
}

#[test]
fn cpanm_pytest_and_java_need_setup() {
    let bad_text = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn package\n";
    assert_eq!(problems("t.yml", bad_text).len(), 3);
    let good = "jobs:\n  j:\n    steps:\n      - uses: actions/setup-java@abc # v5\n      - run: sudo apt-get install -y cpanminus\n      - run: |\n          cpanm --notest X\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: pip install pytest\n      - run: python -m pytest -q\n      - run: mvn package\n";
    assert!(problems("t.yml", good).is_empty());
}
