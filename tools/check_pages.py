"""Check the user pages against docs/pages/functions.md (standard library; --self-test)."""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-fluid-compressible/blob/main/"
_LANG = """Rust=README.md
Go=go/README.md
Python=python/README.md
JavaScript and TypeScript=wasm/js/README.md
C=docs/c-api.md
R=r/README.md
Perl=docs/perl.md
Java=java/README.md
Ada=docs/ada.md
Kotlin=kotlin/README.md
Fortran=fortran/README.md
COBOL=cobol/README.md
MATLAB and Octave=docs/matlab.md
C# and .NET=csharp/README.md
Excel=docs/excel.md
PHP=php/README.md
Swift=swift/README.md
Visual Basic=vb/README.md"""
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{n}]({BASE}{p})" for n, p in (x.split("=") for x in _LANG.splitlines())
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"]
BANNED += ["route O", "route X", "not yet published", "names no overlap"]
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget(?:\.org)?|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)
REGISTRY_STATUS = re.compile(
    r"\b(?:not\s+(?:yet\s+)?published|not\s+yet\s+available|no\s+(?:package\s+)?release\s+yet)\b",
    re.IGNORECASE,
)
SPECIAL = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "java/README.md",
    "csharp/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/*.md",
]
PAGES += ["docs/pages/*.md"]
# The nozzle functions of the C header. Ada and JavaScript pages document each one or list it.
NOZZLE_NAMES = [
    "nozzle_characteristic_velocity",
    "nozzle_choked_flow_parameter",
    "nozzle_choked_mass_flow",
    "nozzle_critical_pressure_ratio",
    "nozzle_discharge_mass_flow",
    "nozzle_mass_flow",
    "nozzle_mass_flow_parameter",
    "nozzle_specific_impulse",
    "nozzle_throat_area_for_mass_flow",
    "nozzle_thrust",
    "nozzle_thrust_coefficient",
    "pipeline_flow_all",
]
NOZZLE_PAGES = ("docs/ada.md", "wasm/js/README.md")
UNCERTAIN_GUIDE = "docs/guide/numbers-with-an-uncertainty.md"



def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.lower().replace("_", "")


def crate_functions(lib_text: str, skip: frozenset[str] = frozenset()) -> list[str]:
    """Return the public function names that the crate root re-exports, but not those in `skip`."""
    names: list[str] = []
    for m in re.finditer(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        found = re.findall(r"\w+", m.group(1))
        names += [n for n in found if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n not in skip]
    return names


def generated_names(root: Path) -> frozenset[str]:
    """Return the names that src/generated/ declares; a tool writes their documentation."""
    found = set()
    for path in (root / "src/generated").glob("*.rs"):
        found.update(re.findall(r"^pub fn (\w+)", path.read_text(), re.MULTILINE))
    return frozenset(found)


def plain_words(text: str) -> dict[str, str]:
    """Map normalised function name to the In plain words paragraph under its header."""
    out: dict[str, str] = {}
    cur = None
    for line in text.splitlines():
        h = re.match(r"#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)", line)
        if h:
            cur = h.group(1)
        elif cur and line.startswith("**In plain words:**"):
            out[norm(cur)] = line.strip()
            cur = None
    return out


def lookup(table: dict[str, str], name: str) -> str | None:
    """Find a function in a table; allow a New prefix (Go)."""
    key = norm(name)
    if key in table:
        return key
    return "new" + key if "new" + key in table else None


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that functions.md has a header and plain words for each function."""
    words = plain_words(text)
    faults = []
    for fn in funcs:
        key = norm(fn)
        if key not in words:
            faults.append(f"no '### {fn}' header with an In plain words paragraph")
        elif len(words[key]) < 40:
            faults.append(f"{fn}: the In plain words paragraph is too short")
    return faults


def check_function_words(text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Check that a page documents each function with the exact plain words."""
    words = plain_words(text)
    skip: set[str] = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        skip |= {norm(n.strip("` .")) for n in m.group(1).split(",")}
    faults = []
    for fn in funcs:
        key = lookup(words, fn)
        if key is None:
            if norm(fn) not in skip:
                faults.append(
                    f"function {fn} is neither documented nor in a 'Not in this language' line"
                )
        elif ref.get(norm(fn)) != words[key]:
            faults.append(f"function {fn}: the In plain words paragraph differs from functions.md")
    return faults


def check_user_page(name: str, text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    special = name.endswith(SPECIAL) or PREP in text
    if not special and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text.split("\n## Technical notes", maxsplit=1)[0]
    faults += [f"banned text {b!r}" for b in BANNED if b in body]
    for line in body.splitlines():
        if not line.lstrip().startswith("|"):
            faults += [
                f"registry availability claim {m.group(0)!r}"
                for m in REGISTRY_ABSENCE.finditer(line)
            ]
            faults += [
                f"registry availability claim {m.group(0)!r}"
                for m in REGISTRY_STATUS.finditer(line)
                if not special
            ]
    if not special:
        faults += check_function_words(text, funcs, ref)
    return faults


def check_uncertain_guide(text: str) -> list[str]:
    """Check the uncertainty guide: banned text, and the second section is the no-change section."""
    faults = [f"banned text {b!r}" for b in BANNED if b in text]
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    if len(sections) < 2 or sections[1] != "Without uncertainty nothing changes":
        faults.append("the second section must be 'Without uncertainty nothing changes'")
    needs = ("Rust", "Python", "Java", "JavaScript", "independent", "first order")
    faults.extend(f"the guide does not mention {need}" for need in needs if need not in text)
    return faults


def run(root: Path) -> int:
    """Check functions.md and every user page; print each fault."""
    funcs = crate_functions((root / "src/lib.rs").read_text(), generated_names(root))
    ref_text = (root / "docs/pages/functions.md").read_text()
    faults = [("docs/pages/functions.md", f) for f in check_functions(ref_text, funcs)]
    ref = plain_words(ref_text)
    seen: set[str] = set()
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            rel = str(path.relative_to(root))
            if rel not in seen:
                seen.add(rel)
                page_funcs, page_ref = funcs, ref
                if rel in NOZZLE_PAGES:
                    page_funcs = funcs + NOZZLE_NAMES
                    page_ref = ref.copy()
                    for n in NOZZLE_NAMES:
                        short = norm(n.removeprefix("nozzle_"))
                        if short in ref:
                            page_ref[norm(n)] = ref[short]
                found = check_user_page(rel, path.read_text(), page_funcs, page_ref)
                faults += [(rel, f) for f in found]
    guide = root / UNCERTAIN_GUIDE
    if not guide.is_file():
        faults.append((UNCERTAIN_GUIDE, "the page is missing"))
    else:
        faults += [(UNCERTAIN_GUIDE, f) for f in check_uncertain_guide(guide.read_text())]
        seen.add(UNCERTAIN_GUIDE)
    for page, fault in faults:
        print(format_fault(page, fault))
    if not faults:
        print(f"check_pages: ok ({len(funcs)} functions, {len(seen)} pages looked at)")
    return 1 if faults else 0


def format_fault(page: str, fault: str) -> str:
    """Include the user page in the check output so a registry claim is actionable."""
    return f"FAIL {page}: {fault}"


def self_test() -> int:
    """Test each fault case."""
    funcs = ["rafter_length", "slope_factor"]
    ref_text = "# T\n" + "".join(
        f"### {n}\n\n**In plain words:** Tells you the answer of {n} in plain words.\n\n"
        for n in funcs
    )
    ref = plain_words(ref_text)
    assert not check_functions(ref_text, funcs)
    assert check_functions(ref_text.replace("### slope_factor", "#### other"), funcs)
    short = ref_text.replace("Tells you the answer of rafter_length in plain words.", "Short.")
    assert check_functions(short, funcs)
    good = f"{LANGUAGES}\n\n### RafterLength\n\n{ref['rafterlength']}\n\n"
    good += f"### NewSlopeFactor\n\n{ref['slopefactor']}\n\n## Release notes\n\nNew.\n\n"
    good += f"## Technical notes\n\nfixture mutants\n\n{FOOTER}\n"
    assert not check_user_page("a.md", good, funcs, ref)
    assert not check_user_page("a.md", "no marker, no checks", funcs, ref)
    left = good.replace(
        "### NewSlopeFactor\n\n" + ref["slopefactor"], "Not in this language: slope_factor"
    )
    assert not check_user_page("a.md", left, funcs, ref)
    bad = {
        "missing function": good.replace("### NewSlopeFactor", "### Other"),
        "changed words": good.replace("answer of rafter_length", "answer"),
        "missing footer": good.replace("home page of", "home of"),
        "banned text": good.replace("New.", "See PLAN.md."),
        "missing languages": good.replace("[Go]", "[Gone]"),
        "missing release notes": good.replace("## Release notes", "## News"),
        "banned in a middle section": good.replace("\n## Technical notes", "\n## Other notes"),
    }
    for case, text in bad.items():
        assert check_user_page("a.md", text, funcs, ref), case
    guide_ok = "# T\n\n## One\n\n## Without uncertainty nothing changes\n\n"
    guide_ok += "Rust Python Java JavaScript independent first order"
    assert not check_uncertain_guide(guide_ok)
    assert check_uncertain_guide(guide_ok.replace("Without uncertainty", "Without"))
    assert check_uncertain_guide(guide_ok + " PLAN.md")
    registry_claim = "The package is not on NuGet yet."
    registry_faults = check_user_page(
        "sample/README.md", good.replace("New.", registry_claim), funcs, ref
    )
    assert registry_faults
    assert "not on NuGet" in registry_faults[0]
    assert format_fault("sample/README.md", registry_faults[0]).startswith("FAIL sample/README.md:")
    for claim in ("The package is not yet published.", "There is no package release yet."):
        status_faults = check_user_page(
            "sample/README.md", good.replace("New.", claim), funcs, ref
        )
        assert status_faults
        assert any("registry availability claim" in fault for fault in status_faults)
    prep = f"{LANGUAGES}\n\n{PREP}\n\nIn preparation.\n\n"
    prep += f"## Release notes\n\nNo release yet.\n\n{FOOTER}\n"
    assert not check_user_page("kotlin/README.md", prep, funcs, ref)
    assert check_user_page("kotlin/README.md", prep.replace(PREP + "\n\n", ""), funcs, ref)
    no_notes = good.replace("## Release notes", "## News")
    assert not check_user_page("functions.md", no_notes, funcs, ref)
    lib = "pub use a::{x_one, Y, z};\npub use b::w_two;\npub use error::Error;"
    assert crate_functions(lib) == ["x_one", "z", "w_two"]
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(Path(__file__).resolve().parent.parent))
