//! Given the Ada package file, when the check runs, then the author and maintainer fields are exact.
//! The file is read at run time. When the ada/ folder is absent (as in the unpacked crate), the test prints a message and passes.

use std::fs;
use std::path::Path;

fn alire_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ada = root.join("ada");
    if !ada.is_dir() {
        println!("ada/ folder not present; skipping alire.toml field check");
        return None;
    }
    let text = fs::read_to_string(ada.join("alire.toml"))
        .expect("ada/alire.toml must exist when ada/ exists");
    Some(text)
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l.trim() == line)
}

#[test]
fn alire_authors_and_maintainers_are_exact() {
    let Some(text) = alire_text() else { return };
    assert!(
        has_line(&text, r#"authors = ["Kevin J. Rice"]"#),
        "authors field wrong"
    );
    assert!(
        has_line(
            &text,
            r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#
        ),
        "maintainers field wrong"
    );
}

#[test]
fn alire_author_fields_appear_once() {
    let Some(text) = alire_text() else { return };
    assert_eq!(
        text.lines()
            .filter(|l| l.trim_start().starts_with("authors"))
            .count(),
        1
    );
    assert_eq!(
        text.lines()
            .filter(|l| l.trim_start().starts_with("maintainers"))
            .count(),
        1
    );
}
