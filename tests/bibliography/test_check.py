"""Check the bibliography against a small temporary repository.

Tests of tools/bibliography.py --check on a small sample tree (standard library; runs in under 1
s).

"""

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
_SPEC = importlib.util.spec_from_file_location("bibliography", ROOT / "tools/bibliography.py")
assert _SPEC is not None
assert _SPEC.loader is not None
bib = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(bib)

WORKS = (
    '[w1]\nkind = "paper"\nauthors = ["A. Author"]\ntitle = "T"\nyear = "2000"\nchecked = "no"\n'
)
SRC = "pub fn alpha<T>() {}\npub fn beta<T>() {}\n"
METHOD = "# Methods\n\n## alpha\n\nText.\n"


class Sample:
    """A small repository in a temporary folder."""

    def __init__(
        self,
        funcs: str,
        gaps: str = "",
        first: str = "",
        method: str = METHOD,
        works: str = WORKS,
    ) -> None:
        """Create a temporary repository containing the sample inputs."""
        self.dir = Path(tempfile.mkdtemp())
        for d in ("src", "spec", "docs/bibliography", "docs/methods", "docs/pages"):
            (self.dir / d).mkdir(parents=True)
        (self.dir / "src/m.rs").write_text(SRC)
        (self.dir / "docs/methods/m.md").write_text(method)
        (self.dir / "docs/bibliography/works.toml").write_text(works)
        (self.dir / "docs/bibliography/functions.toml").write_text(funcs)
        (self.dir / "docs/missing-citations.txt").write_text(gaps)
        (self.dir / "docs/bibliography/first-gaps.txt").write_text(first)

    def faults(self) -> list[str]:
        """Faults of the check, with the files that --write makes first written."""
        reg = bib.load(self.dir)
        try:
            made = bib.outputs(self.dir, reg, bib.scan_src(self.dir), {})
        except KeyError:  # a sample with a broken ref has no written files
            made = {}
        for p, text in made.items():
            (self.dir / p).write_text(text)
        return bib.check(self.dir)


ALPHA = '["alpha"]\nkind = "derived"\nmethod = "docs/methods/m.md#alpha"\n'
BETA = '["beta"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n'


class CheckTest(unittest.TestCase):
    """Check bibliography validation with valid and invalid sample registers."""

    def run_sample(self, *args: str, **kw: str) -> list[str]:
        """Check a sample and register its temporary-directory cleanup."""
        s = Sample(*args, **kw)
        self.addCleanup(shutil.rmtree, s.dir)
        return s.faults()

    def test_good_sample_passes(self) -> None:
        """Check good sample passes."""
        assert not self.run_sample(ALPHA + BETA, "beta\tno source", "beta\n")

    def test_invalid_registers_name_the_fault(self) -> None:
        """Check each invalid register reports its expected function and fault."""
        cases = (
            ("missing entry", (ALPHA,), {}, "beta: no entry"),
            ("missing gap", (ALPHA + BETA,), {}, "beta: not complete"),
            (
                "complete gap",
                (ALPHA + BETA, "alpha\tx\nbeta\tx\n", "alpha\nbeta\n"),
                {},
                "alpha: complete",
            ),
            (
                "missing first gap",
                (ALPHA + BETA, "beta\tx\n", ""),
                {},
                "not in first-gaps.txt",
            ),
            (
                "unknown function",
                (
                    ALPHA + BETA + '["gamma"]\nkind = "derived"\nmethod = "x.md#y"\n',
                    "beta\tx\n",
                    "beta\n",
                ),
                {},
                "gamma: the function does not exist",
            ),
            (
                "unknown work",
                (
                    ALPHA + BETA + 'refs = [{ work = "nope", locator = "p. 1", '
                    'read = "none", role = "formula" }]\n',
                    "beta\tx\n",
                    "beta\n",
                ),
                {},
                "names no work",
            ),
            (
                "missing via",
                (
                    ALPHA + BETA + 'refs = [{ work = "w1", locator = "p. 1", '
                    'read = "via", role = "formula" }]\n',
                    "beta\tx\n",
                    "beta\n",
                ),
                {},
                "needs `via`",
            ),
            (
                "missing heading",
                (ALPHA + BETA, "beta\tx\n", "beta\n"),
                {"method": "# Methods\n"},
                "alpha:",
            ),
        )
        for name, args, kwargs, expected in cases:
            with self.subTest(case=name):
                bad = self.run_sample(*args, **kwargs)
                if name == "missing heading":
                    assert any(b.startswith(expected) and "heading" in b for b in bad), bad
                elif name in {"missing entry", "missing gap", "complete gap", "unknown function"}:
                    assert any(b.startswith(expected) for b in bad), bad
                else:
                    assert any(expected in b for b in bad), bad

    def test_direct_ref_without_locator_fails(self) -> None:
        """Check direct ref without locator fails."""
        for read in ("direct", "via"):
            ref = (
                'refs = [{ work = "w1", via = "w1", locator = '
                '"missing", read = "'
                f"{read}"
                '", role = "formula" }]\n'
            )
            bad = self.run_sample(ALPHA + BETA + ref, "beta\tx\n", "beta\n")
            assert any(f"a {read} ref needs a locator" in b for b in bad), bad

    def test_made_file_is_not_compared(self) -> None:
        """Check works.bib and bibliography.md are written, not compared."""
        s = Sample(ALPHA + BETA, "beta\tx\n", "beta\n")
        self.addCleanup(shutil.rmtree, s.dir)
        (s.dir / "docs/bibliography/works.bib").write_text("changed")
        assert not any("works.bib" in b for b in bib.check(s.dir))

    def test_written_file_that_differs_fails(self) -> None:
        """Check written file that differs fails."""
        s = Sample(ALPHA + BETA, "beta\tx\n", "beta\n")
        self.addCleanup(shutil.rmtree, s.dir)
        assert not s.faults()
        (s.dir / "docs/pages/functions.md").write_text("# F\n\n### alpha\n\ntext\n")
        assert any("functions.md: differs" in b for b in bib.check(s.dir))


if __name__ == "__main__":
    unittest.main()
