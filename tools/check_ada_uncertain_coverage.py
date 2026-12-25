"""Coverage check: every C function with a _u or _propagate form needs a Measured form in ada/.

Usage: python3 -I tools/check_ada_uncertain_coverage.py [--headers DIR] [--ada DIR] [--self-test]
Prints the missing names (C names without the rm_comp_ prefix) in alphabetical order.
Exit 1 when a name is missing, 0 when none is missing. The _f32 form counts with its f64 form.
Standard library only.
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

C_FORM = re.compile(r"\b(?:rm_comp_)?([a-z][a-z0-9_]*?)(?:_f32)?_(?:u|propagate)\s*\(")
ADA_FUNC = re.compile(
    r"\bfunction\s+([A-Za-z][A-Za-z0-9_]*)\s*(\([^)]*\))?\s*return\b",
    re.DOTALL | re.IGNORECASE,
)


# Functions that cannot have a Measured form: C name (no rm_comp_ prefix) -> reason.
# A name here is not reported. An empty reason, or "Not written yet", fails the check.
EXCEPTIONS: dict[str, str] = {}

BAD_REASONS = {"", "not written yet"}


def bad_exceptions(exceptions: dict[str, str]) -> list[str]:
    """Return the sorted names whose reason is empty or is 'Not written yet'."""
    return sorted(n for n, r in exceptions.items() if r.strip().rstrip(".").lower() in BAD_REASONS)


def strip_c_comments(text: str) -> str:
    """Remove C block and line comments."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def c_functions(header_dir: str | Path) -> set[str]:
    """Return the base names that have a _u or _propagate form."""
    names = set()
    for path in sorted(Path(header_dir).glob("*.h")):
        names.update(m.group(1) for m in C_FORM.finditer(strip_c_comments(path.read_text())))
    return names


def ada_functions(ada_dir: str | Path) -> set[str]:
    """Return the lower-case names of Ada functions that take a Measured."""
    names = set()
    for path in sorted(Path(ada_dir).rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", path.read_text())
        for m in ADA_FUNC.finditer(text):
            if m.group(2) and re.search(r"\bF\.Measured\b|\bMeasured\b", m.group(2)):
                names.add(m.group(1).lower())
    return names


def missing(
    header_dir: str | Path, ada_dir: str | Path, exceptions: dict[str, str] | None = None
) -> list[str]:
    """Return the sorted C names with no Ada Measured form and no exception."""
    skip = EXCEPTIONS if exceptions is None else exceptions
    have = ada_functions(ada_dir)
    return sorted(n for n in c_functions(header_dir) if n not in have and n not in skip)


def self_test() -> int:
    """Run the checks on small temporary inputs; return 0 when all pass."""
    spec = "package P is\n  function Foo (X : F.Measured) return F.Measured_Result;\nend P;\n"
    cases = [
        ("int32_t rm_comp_foo_u(rm_measured x);\n", "package P is end P;\n", ["foo"]),
        (
            (
                "int32_t rm_comp_foo_u(rm_measured x);\n"
                "int32_t rm_comp_foo_f32_u(rm_measured_f32 x);\n"
                "int32_t rm_comp_foo_propagate(const double *v);\n"
            ),
            spec,
            [],
        ),
        ("rm_comp_zed_u(a); rm_comp_abc_u(a);\n", "", ["abc", "zed"]),
    ]
    bad = 0
    for header, ada, want in cases:
        with tempfile.TemporaryDirectory() as d:
            h, a = Path(d, "h"), Path(d, "a")
            h.mkdir()
            a.mkdir()
            (h / "x.h").write_text(header)
            (a / "p.ads").write_text(ada)
            got = missing(h, a)
        if got != want:
            print(f"FAIL: want {want} got {got}")
            bad = 1
    if bad_exceptions(
        {"a": "", "b": "Not written yet", "c": "needs a branch string", "d": "  "}
    ) != ["a", "b", "d"]:
        print("FAIL: bad_exceptions")
        bad = 1
    with tempfile.TemporaryDirectory() as d:
        h, a = Path(d, "h"), Path(d, "a")
        h.mkdir()
        a.mkdir()
        (h / "x.h").write_text("rm_comp_foo_u(a);\n")
        if missing(h, a, {"foo": "has no scalar form"}) != []:
            print("FAIL: exception not honoured")
            bad = 1
    return bad


def main() -> int:
    """Run the check and return the exit code."""
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--headers", default=str(root / "capi" / "include"))
    ap.add_argument("--ada", default=str(root / "ada"))
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument(
        "--except",
        dest="excepts",
        action="append",
        default=[],
        metavar="NAME=REASON",
        help="add an exception (for tests); repeat as needed",
    )
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    exceptions = dict(EXCEPTIONS)
    for item in args.excepts:
        name, _, reason = item.partition("=")
        exceptions[name] = reason
    bad = bad_exceptions(exceptions)
    if bad:
        for name in bad:
            print(name)
        return 1
    found = missing(args.headers, args.ada, exceptions)
    for name in found:
        print(name)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
