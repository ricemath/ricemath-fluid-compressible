"""Check the user pages (standard library only). Use --self-test to test the checker itself.

docs/pages/functions.md holds the plain words of each public function. A page with the line
<!-- user-page --> must have the Languages line, the footer, "## Release notes", no banned text
outside a last "## Technical notes" section, and the exact plain words of each function that it
documents. A page may leave out a function only with a line "Not in this language: <names>".
"""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-fluid-compressible/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{name}]({link})"
    for name, link in [
        ("Rust", BASE + "README.md"),
        ("Go", BASE + "go/README.md"),
        ("Python", BASE + "python/README.md"),
        ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
        ("C", BASE + "docs/c-api.md"),
        ("R (under construction)", UC + "r"),
        ("Perl", BASE + "docs/perl.md"),
        ("Java (under construction)", UC + "java"),
        ("Ada (under construction)", UC + "ada"),
        ("Kotlin (under construction)", UC + "kotlin"),
        ("Fortran (under construction)", UC + "fortran"),
        ("MATLAB and Octave", BASE + "docs/matlab.md"),
        ("C# and .NET (under construction)", UC + "csharp"),
        ("Excel", BASE + "docs/excel.md"),
        ("PHP (under construction)", UC + "php"),
        ("Swift (under construction)", UC + "swift"),
        ("Visual Basic (under construction)", UC + "vb"),
    ]
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + BASE
    + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
SPECIAL = ("functions.md", "under-construction.md")
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]


def norm(name):
    return name.lower().replace("_", "")


def crate_functions(lib_text):
    names = []
    for m in re.finditer(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        names += [
            n
            for n in re.findall(r"\w+", m.group(1))
            if re.fullmatch(r"[a-z][a-z0-9_]*", n)
        ]
    return names


def plain_words(text):
    """Map normalised function name -> the In plain words paragraph under its header."""
    out, cur = {}, None
    for line in text.splitlines():
        h = re.match(r"#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)", line)
        if h:
            cur = h.group(1)
            continue
        if cur and line.startswith("**In plain words:**"):
            out[norm(cur)] = line.strip()
            cur = None
    return out


def lookup(table, name):
    key = norm(name)
    if key in table:
        return key
    return "new" + key if "new" + key in table else None


def check_functions(text, funcs):
    words = plain_words(text)
    faults = []
    for fn in funcs:
        key = norm(fn)
        if key not in words:
            faults.append(f"no '### {fn}' header with an In plain words paragraph")
        elif len(words[key]) < 40:
            faults.append(f"{fn}: the In plain words paragraph is too short")
    return faults


def check_user_page(name, text, funcs, ref):
    if MARK not in text:
        return []
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if not name.endswith(SPECIAL) and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text.split("\n## Technical notes")[0]
    for b in BANNED:
        if b in body:
            faults.append(f"banned text {b!r}")
    if name.endswith(SPECIAL):
        return faults
    words = plain_words(text)
    skip = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        skip |= {norm(n.strip("` .")) for n in m.group(1).split(",")}
    for fn in funcs:
        key = lookup(words, fn)
        if key is None:
            if norm(fn) not in skip:
                faults.append(
                    f"function {fn} is neither documented nor in a 'Not in this language' line"
                )
        elif ref.get(norm(fn)) != words[key]:
            faults.append(
                f"function {fn}: the In plain words paragraph differs from functions.md"
            )
    return faults


def run(root):
    funcs = crate_functions((root / "src/lib.rs").read_text())
    ref_text = (root / "docs/pages/functions.md").read_text()
    faults = [("docs/pages/functions.md", f) for f in check_functions(ref_text, funcs)]
    ref = plain_words(ref_text)
    seen = set()
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            rel = str(path.relative_to(root))
            if rel in seen:
                continue
            seen.add(rel)
            faults += [
                (rel, f) for f in check_user_page(rel, path.read_text(), funcs, ref)
            ]
    for page, fault in faults:
        print(f"FAIL {page}: {fault}")
    if not faults:
        print(f"check_pages: ok ({len(funcs)} functions, {len(seen)} pages looked at)")
    return 1 if faults else 0


def self_test():
    funcs = ["rafter_length", "slope_factor"]
    ref_text = "# T\n" + "".join(
        f"### {n}\n\n**In plain words:** Tells you the answer of {n} in plain words.\n\n"
        for n in funcs
    )
    ref = plain_words(ref_text)
    assert check_functions(ref_text, funcs) == []
    assert check_functions(ref_text.replace("### slope_factor", "#### other"), funcs)
    assert check_functions(
        ref_text.replace(
            "Tells you the answer of rafter_length in plain words.", "Short."
        ),
        funcs,
    )
    good = (
        LANGUAGES
        + "\n\n### RafterLength\n\n"
        + ref["rafterlength"]
        + "\n\n### NewSlopeFactor\n\n"
        + ref["slopefactor"]
        + "\n\n## Release notes\n\nNew.\n\n## Technical notes\n\nfixture mutants\n\n"
        + FOOTER
        + "\n"
    )
    assert check_user_page("a.md", good, funcs, ref) == []
    assert check_user_page("a.md", "no marker, no checks", funcs, ref) == []
    left = good.replace(
        "### NewSlopeFactor\n\n" + ref["slopefactor"],
        "Not in this language: slope_factor",
    )
    assert check_user_page("a.md", left, funcs, ref) == []
    bad = {
        "missing function": good.replace("### NewSlopeFactor", "### Other"),
        "changed words": good.replace("answer of rafter_length", "answer"),
        "missing footer": good.replace("home page of", "home of"),
        "banned text": good.replace("New.", "See PLAN.md."),
        "missing languages": good.replace("| Go |", "| Gone |").replace(
            "[Go]", "[Gone]"
        ),
        "missing release notes": good.replace("## Release notes", "## News"),
        "banned in last section only": good.replace(
            "\n## Technical notes", "\n## Other notes"
        ),
    }
    for case, text in bad.items():
        assert check_user_page("a.md", text, funcs, ref), case
    assert (
        check_user_page(
            "functions.md", good.replace("## Release notes", "## News"), funcs, ref
        )
        == []
    )
    assert crate_functions(
        "pub use a::{x_one, Y, z};\npub use b::w_two;\npub use error::Error;"
    ) == ["x_one", "z", "w_two"]
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(Path(__file__).resolve().parent.parent))
