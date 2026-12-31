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
    for (p, cmd) in [
        (
            "csharp/README.md",
            "dotnet add package RiceMath.FluidCompressible",
        ),
        ("java/README.md", "<dependency>"),
        ("docs/perl.md", "cpanm Math::RiceMath::FluidCompressible"),
    ] {
        let s = page(p);
        let a = s.find(cmd).unwrap_or_else(|| panic!("{p}: missing {cmd}"));
        let b = s
            .find("If the registry does not have this version")
            .unwrap_or_else(|| panic!("{p}"));
        assert!(a < b, "{p}");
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
fn readme_has_perl_install_command_before_source_steps() {
    let s = page("README.md");
    let a = s.find("cpanm Math::RiceMath::FluidCompressible").unwrap();
    let b = s
        .find("If the registry does not have this version")
        .unwrap();
    assert!(a < b);
    let p = page("perl/README.md");
    assert!(p.contains("cpanm Math::RiceMath::FluidCompressible"));
    assert!(p.contains("If the registry does not have this version"));
}
