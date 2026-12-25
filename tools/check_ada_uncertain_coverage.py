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
import unittest
from pathlib import Path

C_FORM = re.compile(r"\b(?:rm_comp_)?([a-z][a-z0-9_]*?)(?:_f32)?_(?:u|propagate)\s*\(")
ADA_FUNC = re.compile(r"\bfunction\s+([A-Za-z][A-Za-z0-9_]*)\s*(\([^;]*?\))?\s*return\b", re.S | re.I)


def strip_c_comments(text):
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    return re.sub(r"//[^\n]*", " ", text)


def c_functions(header_dir):
    names = set()
    for path in sorted(Path(header_dir).glob("*.h")):
        for m in C_FORM.finditer(strip_c_comments(path.read_text())):
            names.add(m.group(1))
    return names


def ada_functions(ada_dir):
    names = set()
    for path in sorted(Path(ada_dir).rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", path.read_text())
        for m in ADA_FUNC.finditer(text):
            if m.group(2) and re.search(r"\bF\.Measured\b|\bMeasured\b", m.group(2)):
                names.add(m.group(1).lower())
    return names


def missing(header_dir, ada_dir):
    have = ada_functions(ada_dir)
    return sorted(n for n in c_functions(header_dir) if n not in have)


class SelfTest(unittest.TestCase):
    def tree(self, header, spec):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        h = Path(d.name, "h")
        a = Path(d.name, "a")
        h.mkdir()
        a.mkdir()
        (h / "x.h").write_text(header)
        (a / "p.ads").write_text(spec)
        return h, a

    def test_missing_form_is_reported(self):
        h, a = self.tree("int32_t rm_comp_foo_u(rm_measured x);\n", "package P is end P;\n")
        self.assertEqual(missing(h, a), ["foo"])

    def test_f32_counts_with_f64(self):
        h, a = self.tree(
            "int32_t rm_comp_foo_u(rm_measured x);\nint32_t rm_comp_foo_f32_u(rm_measured_f32 x);\n"
            "int32_t rm_comp_foo_propagate(const double *v);\n",
            "package P is\n  function Foo (X : F.Measured) return F.Measured_Result;\nend P;\n",
        )
        self.assertEqual(c_functions(h), {"foo"})
        self.assertEqual(missing(h, a), [])

    def test_alphabetical(self):
        h, a = self.tree("rm_comp_zed_u(a); rm_comp_abc_u(a);\n", "")
        self.assertEqual(missing(h, a), ["abc", "zed"])


def main():
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--headers", default=str(root / "capi" / "include"))
    ap.add_argument("--ada", default=str(root / "ada"))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        unittest.main(argv=[sys.argv[0]])
        return 0
    found = missing(args.headers, args.ada)
    for name in found:
        print(name)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
