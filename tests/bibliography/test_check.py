"""Tests of tools/bibliography.py --check on a small sample tree (standard library; runs in under 1 s)."""

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
_SPEC = importlib.util.spec_from_file_location(
    "bibliography", ROOT / "tools/bibliography.py"
)
assert _SPEC is not None and _SPEC.loader is not None
bib = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(bib)

WORKS = '[w1]\nkind = "paper"\nauthors = ["A. Author"]\ntitle = "T"\nyear = "2000"\nchecked = "no"\n'
SRC = "pub fn alpha<T>() {}\npub fn beta<T>() {}\n"
METHOD = "# Methods\n\n## alpha\n\nText.\n"


class Sample:
    """A small repository in a temporary folder."""

    def __init__(self, funcs, gaps="", first="", method=METHOD, works=WORKS):
        self.dir = Path(tempfile.mkdtemp())
        for d in ("src", "spec", "docs/bibliography", "docs/methods", "docs/pages"):
            (self.dir / d).mkdir(parents=True)
        (self.dir / "src/m.rs").write_text(SRC)
        (self.dir / "docs/methods/m.md").write_text(method)
        (self.dir / "docs/bibliography/works.toml").write_text(works)
        (self.dir / "docs/bibliography/functions.toml").write_text(funcs)
        (self.dir / "docs/missing-citations.txt").write_text(gaps)
        (self.dir / "docs/bibliography/first-gaps.txt").write_text(first)
        (self.dir / "README.md").write_text("# R\n\nText\n\n## Release notes\n")

    def faults(self):
        """Faults of the check, with the files that --write makes first written."""
        reg = bib.load(self.dir)
        try:
            made = bib.outputs(self.dir, reg, bib.scan_src(self.dir), {})
        except KeyError:  # a sample with a broken ref has no written files
            made = {}
        for p, text in made.items():
            (self.dir / p).write_text(text)
        return bib.check(self.dir)

    def close(self):
        shutil.rmtree(self.dir)


ALPHA = '["alpha"]\nkind = "derived"\nmethod = "docs/methods/m.md#alpha"\n'
BETA = '["beta"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n'


class CheckTest(unittest.TestCase):
    def run_sample(self, *args, **kw):
        s = Sample(*args, **kw)
        self.addCleanup(s.close)
        return s.faults()

    def test_good_sample_passes(self):
        self.assertEqual(self.run_sample(ALPHA + BETA, "beta\tno source", "beta\n"), [])

    def test_function_without_entry_fails_and_names_it(self):
        bad = self.run_sample(ALPHA)
        self.assertTrue(any(b.startswith("beta: no entry") for b in bad), bad)

    def test_incomplete_function_must_be_in_gap_list(self):
        bad = self.run_sample(ALPHA + BETA)
        self.assertTrue(any(b.startswith("beta: not complete") for b in bad), bad)

    def test_complete_function_in_gap_list_fails(self):
        bad = self.run_sample(ALPHA + BETA, "alpha\tx\nbeta\tx\n", "alpha\nbeta\n")
        self.assertTrue(any(b.startswith("alpha: complete") for b in bad), bad)

    def test_gap_name_not_in_first_gaps_fails(self):
        bad = self.run_sample(ALPHA + BETA, "beta\tx\n", "")
        self.assertTrue(any("not in first-gaps.txt" in b for b in bad), bad)

    def test_name_not_in_src_fails(self):
        bad = self.run_sample(
            ALPHA + BETA + '["gamma"]\nkind = "derived"\nmethod = "x.md#y"\n',
            "beta\tx\n",
            "beta\n",
        )
        self.assertTrue(
            any(b.startswith("gamma: the function does not exist") for b in bad), bad
        )

    def test_ref_without_work_fails(self):
        beta = (
            BETA
            + 'refs = [{ work = "nope", locator = "p. 1", read = "none", role = "formula" }]\n'
        )
        bad = self.run_sample(ALPHA + beta, "beta\tx\n", "beta\n")
        self.assertTrue(any("names no work" in b for b in bad), bad)

    def test_missing_via_fails(self):
        beta = (
            BETA
            + 'refs = [{ work = "w1", locator = "p. 1", read = "via", role = "formula" }]\n'
        )
        bad = self.run_sample(ALPHA + beta, "beta\tx\n", "beta\n")
        self.assertTrue(any("needs `via`" in b for b in bad), bad)

    def test_missing_heading_fails(self):
        bad = self.run_sample(ALPHA + BETA, "beta\tx\n", "beta\n", method="# Methods\n")
        self.assertTrue(any("heading" in b and b.startswith("alpha") for b in bad), bad)

    def test_direct_ref_without_locator_fails(self):
        for read in ("direct", "via"):
            ref = f'refs = [{{ work = "w1", via = "w1", locator = "missing", read = "{read}", role = "formula" }}]\n'
            bad = self.run_sample(ALPHA + BETA + ref, "beta\tx\n", "beta\n")
            self.assertTrue(any(f"a {read} ref needs a locator" in b for b in bad), bad)

    def test_written_file_that_differs_fails(self):
        s = Sample(ALPHA + BETA, "beta\tx\n", "beta\n")
        self.addCleanup(s.close)
        self.assertEqual(s.faults(), [])
        (s.dir / "docs/bibliography/works.bib").write_text("changed")
        self.assertTrue(any("works.bib: differs" in b for b in bib.check(s.dir)))


if __name__ == "__main__":
    unittest.main()
