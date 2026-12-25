//! The user pages say only what a user can do today.
use std::fs;

fn page(p: &str) -> String {
    fs::read_to_string(format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn no_page_claims_unsafe_free_without_the_simd_note() {
    for p in ["README.md", "docs/c-api.md"] {
        let s = page(p);
        assert!(!s.contains("the crate forbids it"), "{p}");
        assert!(!s.contains("It forbids unsafe code"), "{p}");
        assert!(!s.contains("no `unsafe` code and no allocation"), "{p}");
        assert!(s.contains("`simd`"), "{p}");
    }
}

#[test]
fn registry_commands_follow_source_steps() {
    for (p, lead, cmd) in [
        (
            "csharp/README.md",
            "When the package is on NuGet, this command installs it",
            "dotnet add package",
        ),
        (
            "java/README.md",
            "When the package is on Maven Central, this command installs it",
            "<dependency>",
        ),
        (
            "docs/perl.md",
            "When the package is on CPAN, this command installs it",
            "cpanm Math",
        ),
    ] {
        let s = page(p);
        let a = s
            .find("Until then, build it from the source")
            .unwrap_or_else(|| panic!("{p}"));
        let b = s.find(lead).unwrap_or_else(|| panic!("{p}"));
        assert!(a < b, "{p}");
        assert!(s[b..].contains(cmd), "{p}");
    }
}

#[test]
fn ada_page_does_not_claim_alr_with_works_alone() {
    let s = page("docs/ada.md");
    for line in s.lines().filter(|l| l.starts_with("alr with")) {
        assert!(line.contains("--use="), "{line}");
    }
}

#[test]
fn readme_says_perl_package_is_not_on_cpan() {
    assert!(!page("README.md").contains("`cpanm Math::RiceMath"));
    assert!(page("perl/README.md").contains("not on CPAN yet"));
}
