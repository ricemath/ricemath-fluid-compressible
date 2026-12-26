//! Helper for the tests that read `nm`: the set of defined, global names in the text of `nm -g`.
//! Linux prints the plain C name; macOS (Apple target vendor) prints one more leading `_`.
//! The text is read also when `nm` exits with an error (Xcode nm does so for some Rust standard
//! library members while still printing the symbols of this crate).

use std::path::Path;
use std::process::Command;

/// Names of the defined global symbols in the text of `nm -g`.
///
/// Each line gives the symbol type as the second-to-last word and the name as the last word. A
/// type is a defined global when it is an upper-case letter other than `U` (undefined). One leading
/// `_` is removed only when `apple` is true.
#[must_use]
pub fn defined_global_names(listing: &str, apple: bool) -> Vec<String> {
    listing
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() < 2 {
                return None;
            }
            let kind = words[words.len() - 2];
            let defined_global =
                kind.len() == 1 && kind.chars().all(|c| c.is_ascii_uppercase() && c != 'U');
            if !defined_global {
                return None;
            }
            let name = words[words.len() - 1];
            let name = if apple {
                name.strip_prefix('_').unwrap_or(name)
            } else {
                name
            };
            Some(name.to_string())
        })
        .collect()
}

/// Checks that the listing is not empty and that each wanted name is a defined global.
///
/// # Errors
///
/// Returns the reason when the listing is empty or when a wanted name is missing.
pub fn check_exports(listing: &str, wanted: &[String], apple: bool) -> Result<(), String> {
    let names = defined_global_names(listing, apple);
    if names.is_empty() {
        return Err("nm listed no defined global symbol".to_string());
    }
    for n in wanted {
        if !names.iter().any(|x| x == n) {
            return Err(format!("{n} is not exported"));
        }
    }
    Ok(())
}

/// Runs `nm -g` on `lib` and returns its standard output, also when `nm` exits with an error.
///
/// # Panics
///
/// Panics when `nm` does not start.
#[must_use]
pub fn nm_listing(lib: &Path) -> String {
    let out = Command::new("nm")
        .arg("-g")
        .arg(lib)
        .output()
        .expect("nm runs");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{check_exports, defined_global_names};

    const LINUX: &str = "\nlib.a:\n\n0000000000000000 T rm_comp_a\n0000000000000010 T rm_comp_b\n                 U memcpy\n0000000000000020 D rm_table\n";
    const MACOS: &str = "lib.a(x.o):\n0000000000000000 T _rm_comp_a\n0000000000000010 T _rm_comp_b\n                 U _memcpy\n";

    fn wanted(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| (*s).to_string()).collect()
    }

    // Given the Linux form of nm, when the names are read, then the plain names are returned and
    // undefined names are left out.
    #[test]
    fn linux_form_gives_plain_names() {
        assert_eq!(
            defined_global_names(LINUX, false),
            ["rm_comp_a", "rm_comp_b", "rm_table"]
        );
        assert!(check_exports(LINUX, &wanted(&["rm_comp_a", "rm_table"]), false).is_ok());
    }

    // Given the macOS form of nm, when the names are read with the apple flag, then one leading
    // underscore is removed from each name.
    #[test]
    fn macos_form_removes_one_underscore() {
        assert_eq!(
            defined_global_names(MACOS, true),
            ["rm_comp_a", "rm_comp_b"]
        );
        assert!(check_exports(MACOS, &wanted(&["rm_comp_b"]), true).is_ok());
    }

    // Given the Linux form read as macOS, when the names are read, then nothing is stripped from
    // names without a leading underscore.
    #[test]
    fn apple_flag_keeps_names_without_underscore() {
        assert_eq!(defined_global_names(LINUX, true)[0], "rm_comp_a");
    }

    // Given a missing symbol, when the check runs, then it fails and names the symbol.
    #[test]
    fn missing_symbol_fails() {
        let err = check_exports(LINUX, &wanted(&["rm_missing"]), false).unwrap_err();
        assert!(err.contains("rm_missing"));
        assert!(check_exports(MACOS, &wanted(&["rm_comp_a"]), false).is_err());
    }

    // Given an empty listing, when the check runs, then it fails even with no wanted names.
    #[test]
    fn empty_listing_fails() {
        assert!(check_exports("", &[], false).is_err());
        assert!(check_exports("lib.a:\n\n", &wanted(&["rm_comp_a"]), true).is_err());
    }
}
