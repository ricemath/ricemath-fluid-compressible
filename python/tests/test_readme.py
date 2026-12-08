# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: the example, its output, the package metadata and the text."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output() -> None:
    """Given the first Python block, when run, then it prints the block that follows it."""
    found = re.search(
        r"^```python\n(.*?)^```\n(?:(?!```).)*^```text\n(.*?)^```$",
        README,
        re.MULTILINE | re.DOTALL,
    )
    assert found
    code, expected = found.groups()
    assert code == README.split("```python\n", 1)[1].split("```", 1)[0]
    process = subprocess.run(
        (sys.executable, "-c", code),
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert process.stdout == expected


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the four project URLs."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one starts with https."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([a-z]+:[^>]*)>", README, re.MULTILINE)
    targets = ["".join(groups) for groups in links]
    assert targets
    assert [target for target in targets if not target.startswith("https://")] == []


def test_readme_has_no_text_about_the_repository_work() -> None:
    """Given the readme, when searched, then the forbidden strings do not occur."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_readme_names_every_function() -> None:
    """Given the public functions, when the readme is read, then it names each f64 form."""
    import pyrmathfluidcompressible as package

    names = set(vars(package)["__all__"])
    functions = {n for n in names if n.islower() and not n.endswith("_f32")}
    assert functions <= set(re.findall(r"`([a-z0-9_]+)`", README))
