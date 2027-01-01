# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: the example, its output, the package metadata and the text."""

import re
import runpy
import tomllib
from pathlib import Path

import pyrmathfluidcompressible as package
import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


EXAMPLES = re.findall(
    r"^```python\n((?:(?!```).)*)^```\n\nOutput:\n\n```text\n((?:(?!```).)*)^```$",
    README,
    re.MULTILINE | re.DOTALL,
)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Numbers with an uncertainty (optional)",
    "Release notes",
    "Help",
]


def test_sections_are_in_the_documented_order() -> None:
    """Given the readme, when its level-2 titles are read, then they have the documented order."""
    assert re.findall(r"^## (.*)$", README, re.MULTILINE) == SECTIONS
    assert README.startswith("# pyrmathfluidcompressible\n\n**Languages:**")


def test_every_example_prints_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each Python block with an Output block, when run, then it prints that output."""
    assert len(EXAMPLES) >= 52
    for number, (code, expected) in enumerate(EXAMPLES):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        capsys.readouterr()
        runpy.run_path(str(script))
        assert capsys.readouterr().out == expected, code


def test_every_function_has_its_own_section_with_all_parts() -> None:
    """Given the public functions, when the readme is read, then each has a full section."""
    names = set(vars(package)["__all__"])
    functions = sorted(n for n in names if n.islower() and not n.endswith("_f32"))
    parts = ("**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**")
    parts += ("**Errors:**", "**Example:**", "**Method:**")
    for name in functions:
        pattern = rf"^### `{name}`$(.*?)(?=^##)"
        found = re.search(pattern, README + "\n## end", re.MULTILINE | re.DOTALL)
        assert found, name
        assert [p for p in parts if p not in found.group(1)] == [], name
        assert f"`{name}_f32`" in found.group(1)


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the four project URLs."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each is absolute or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([a-z]+:[^>]*)>", README, re.MULTILINE)
    targets = ["".join(groups) for groups in links]
    assert targets
    assert [t for t in targets if not t.startswith(("https://", "#"))] == []
    anchors = set(re.findall(r"^#{2,3} `?([A-Za-z0-9_ ]+?)`?$", README, re.MULTILINE))
    anchors = {a.lower().replace(" ", "-") for a in anchors}
    assert [t for t in targets if t.startswith("#") and t[1:] not in anchors] == []


def test_readme_has_no_text_about_the_repository_work() -> None:
    """Given the readme, when searched, then the forbidden strings do not occur."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_readme_names_every_function() -> None:
    """Given the public functions, when the readme is read, then it names each f64 form."""
    names = set(vars(package)["__all__"])
    functions = {n for n in names if n.islower() and not n.endswith("_f32")}
    assert functions <= set(re.findall(r"`([a-z0-9_]+)`", README))
