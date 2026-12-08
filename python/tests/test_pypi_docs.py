# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI page links: files, links, URLs, text and examples."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
DOCS = [ROOT / "docs" / name for name in NAMES]
BASE = "https://github.com/ricemath/ricemath-fluid-compressible/blob/main/"
RUN = (DOCS[0], DOCS[2])


def read(path: Path) -> str:
    """Return the UTF-8 text of `path`."""
    return path.read_text(encoding="utf-8")


BLOCKS = [
    pytest.param(block, id=f"{path.stem}-{number}")
    for path in RUN
    for number, block in enumerate(re.findall(r"^```python\n(.*?)^```$", read(path), re.MULTILINE | re.DOTALL))
    if block.split("\n", 1)[0] != "# not run"
]


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_document_exists_with_a_title(path: Path) -> None:
    """Given the head, when a document is read, then it starts with a level 1 heading."""
    assert read(path).startswith("# ")


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_relative_links_point_to_files(path: Path) -> None:
    """Given a document, when its relative links are followed, then each file exists."""
    links = re.findall(r"\]\(([^)\s]+)\)", read(path))
    local = [link.split("#")[0] for link in links if not re.match(r"[a-z]+:|#", link)]
    assert [link for link in local if not (path.parent / link).is_file()] == []


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_no_text_about_the_repository_work(path: Path) -> None:
    """Given a document, when searched, then the forbidden strings do not occur."""
    text = read(path)
    assert [s for s in ("factory-progress", "dev-0", "owner", "path/to/") if s in text] == []


def test_pyproject_has_the_document_urls() -> None:
    """Given pyproject.toml, when read, then the new URL keys are absolute https URLs."""
    urls = tomllib.loads(read(ROOT / "python" / "pyproject.toml"))["project"]["urls"]
    want = {
        "Install": "docs/python-install.md",
        "Wheels": "docs/python-wheels.md",
        "Python notes": "docs/python-notes.md",
        "Changelog": "CHANGELOG.md",
    }
    assert {key: urls.get(key) for key in want} == {key: BASE + p for key, p in want.items()}
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(urls)


def test_readme_links_the_documents() -> None:
    """Given python/README.md, when its Install part is read, then it links the documents."""
    install = read(ROOT / "python" / "README.md").split("## Install\n", 1)[1].split("\n## ")[0]
    assert [name for name in NAMES if f"({BASE}docs/{name})" not in install] == []


def test_install_document_has_the_required_parts() -> None:
    """Given the install guide, when read, then it has the commands and the variable."""
    text = read(DOCS[0])
    parts = (
        "pip install pyrmathfluidcompressible",
        "Python 3.11 or later",
        "source .venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
        "maturin build --offline --release --locked",
        "RICEMATH_FLUID_COMPRESSIBLE_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathfluidcompressible",
    )
    assert [part for part in parts if part not in text] == []


def test_wheel_table_has_one_row_for_each_workflow_runner() -> None:
    """Given wheels.yml, when compared with the table, then each runner has one row."""
    runners = re.findall(r"- os: (\S+)", read(ROOT / ".github" / "workflows" / "wheels.yml"))
    rows = re.findall(r"^\|.*\| `cp311-abi3` \| `([^`]+)` \|$", read(DOCS[1]), re.MULTILINE)
    assert runners
    assert sorted(rows) == sorted(runners)


@pytest.mark.parametrize("block", BLOCKS)
def test_python_block_runs(block: str, tmp_path: Path) -> None:
    """Given a Python block of the guides, when it runs, then it raises no error."""
    script = tmp_path / "block.py"
    script.write_text(block, encoding="utf-8")
    runpy.run_path(str(script))
