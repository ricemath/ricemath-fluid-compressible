#!/usr/bin/env python3
"""Check that every public function in src/**/*.rs has the rustdoc sections
Usage, Examples and See also, and Errors when it returns Result.

Standard library only. Prints file:line and the missing sections. Exit 1 when any is missing.
Run: python3 -I tools/lint/check_fn_docs.py [--self-test]
"""
import re
import sys
from pathlib import Path

FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING_RE = re.compile(r"^\s*///\s*#\s+(.+?)\s*$")
RESULT_RE = re.compile(r"->\s*(?:\w+::)*Result\b")


def signature(lines, i):
    """Text of the signature from line i up to the opening brace or semicolon."""
    text = ""
    while i < len(lines):
        text += lines[i] + "\n"
        if "{" in lines[i] or ";" in lines[i]:
            break
        i += 1
    return text.split("{")[0]


def headings_above(lines, i):
    """Doc headings of the /// block directly above line i (attributes skipped)."""
    found = set()
    j = i - 1
    while j >= 0:
        s = lines[j].strip()
        if s.startswith("///"):
            h = HEADING_RE.match(lines[j])
            if h:
                found.add(h.group(1))
        elif not s.startswith("#["):
            break
        j -= 1
    return found


def check_text(text):
    """Return a list of (line number, function name, missing sections)."""
    lines = text.splitlines()
    problems = []
    for i, line in enumerate(lines):
        m = FN_RE.match(line)
        if not m:
            continue
        need = ["Usage", "Examples", "See also"]
        if RESULT_RE.search(signature(lines, i)):
            need.insert(1, "Errors")
        found = headings_above(lines, i)
        missing = [n for n in need if n not in found]
        if missing:
            problems.append((i + 1, m.group(1), missing))
    return problems


def self_test():
    bad = "/// Doc.\npub fn f() -> Result<f64, E> {\n}\n"
    assert check_text(bad)[0][2] == ["Usage", "Errors", "Examples", "See also"]
    good = "/// # Usage\n/// # Examples\n/// # See also\n#[inline]\npub fn g() -> f64 {\n}\n"
    assert check_text(good) == []
    multi = "/// # Usage\n/// # Examples\n/// # See also\npub fn g(\n a: f64,\n) -> Result<f64, E> {\n}\n"
    assert check_text(multi)[0][2] == ["Errors"]
    print("self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    root = Path(__file__).resolve().parent.parent.parent
    failed = False
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root)
        for line, name, missing in check_text(path.read_text(encoding="utf-8")):
            print(f"{rel}:{line}: pub fn {name}: missing {', '.join(missing)}")
            failed = True
    if failed:
        return 1
    print("check_fn_docs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
