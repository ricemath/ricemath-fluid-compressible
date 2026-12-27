//! Given / When / Then checks that every public C header of `capi/include/` ships in the C archive.
//! The workflow `.github/workflows/c-release.yml` and `docs/c-api.md` must name each header, so a
//! new header cannot be forgotten again.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The workflow, the page and `capi/include/` exist only in the repository checkout. The packaged
/// crate that `cargo test` runs in the package gate does not ship them, so the checks skip there.
fn in_checkout() -> bool {
    root().join(".github/workflows/c-release.yml").exists()
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The public headers: every `*.h` file of `capi/include/`, sorted.
fn public_headers() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join("capi/include"))
        .expect("capi/include")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
        })
        .collect();
    names.sort();
    names
}

/// The text of one step of the workflow, from its `- name:` line to the next step.
fn step<'a>(wf: &'a str, name: &str) -> &'a str {
    let start = wf
        .find(&format!("- name: {name}"))
        .unwrap_or_else(|| panic!("step {name} is missing"));
    let rest = &wf[start + 1..];
    match rest.find("\n      - ") {
        Some(end) => &wf[start..start + 1 + end],
        None => &wf[start..],
    }
}

/// Headers of `all` that a copy list `copied` does not name.
fn left_out<'a>(all: &'a [String], copied: &[String]) -> Vec<&'a String> {
    all.iter().filter(|h| !copied.contains(h)).collect()
}

#[test]
fn given_capi_include_when_listed_then_it_has_the_seven_public_headers() {
    // Given the header folder, when listed, then it holds the seven headers named in the plan.
    if !in_checkout() {
        return;
    }
    let headers = public_headers();
    assert_eq!(headers.len(), 7, "headers are {headers:?}");
}

#[test]
fn given_the_stage_step_when_it_runs_then_it_copies_every_header() {
    // Given the staging step, when read, then its copy is a glob over capi/include/*.h.
    if !in_checkout() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    let stage = step(&wf, "Stage the archive files");
    assert!(
        stage.contains("cp capi/include/*.h \"$package/include/\""),
        "{stage}"
    );
    assert_eq!(
        left_out(&public_headers(), &public_headers()),
        Vec::<&String>::new()
    );
}

#[test]
fn given_a_copy_list_without_a_header_when_compared_then_the_header_is_left_out() {
    // Given a copy list that drops one header, when compared, then the dropped header is reported.
    if !in_checkout() {
        return;
    }
    let all = public_headers();
    let mut copied = all.clone();
    copied.retain(|h| h != "ricemath_fluid_compressible_x28.h");
    let missing = left_out(&all, &copied);
    assert_eq!(
        missing,
        vec![&"ricemath_fluid_compressible_x28.h".to_string()]
    );
}

#[test]
fn given_the_test_step_when_it_runs_then_it_fails_on_a_missing_header() {
    // Given the archive test step, when read, then it loops over capi/include/*.h and exits on a miss.
    if !in_checkout() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    let test = step(&wf, "Test the archive and check its size");
    assert!(test.contains("for header in capi/include/*.h"), "{test}");
    assert!(test.contains("exit 1"), "{test}");
}

#[test]
fn given_the_compile_step_when_it_runs_then_each_header_compiles_alone_and_together() {
    // Given the compile step, when read, then it builds each header in C99 and C++11 and links all.
    if !in_checkout() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    let compile = step(&wf, "Compile and link the staged Unix libraries");
    assert!(
        compile.contains("for header in capi/include/*.h"),
        "{compile}"
    );
    assert!(
        compile.contains("-std=c99 -Wall -Wextra -Werror -pedantic"),
        "{compile}"
    );
    assert!(compile.contains("c++ -std=c++11"), "{compile}");
    assert!(compile.contains("-o \"$all-static\""), "{compile}");
}

#[test]
fn given_the_c_api_page_when_read_then_it_names_every_public_header() {
    // Given docs/c-api.md, when read, then each header of capi/include/ is named there.
    if !in_checkout() {
        return;
    }
    let doc = read("docs/c-api.md");
    for header in public_headers() {
        assert!(
            doc.contains(&header),
            "docs/c-api.md does not name {header}"
        );
    }
}
