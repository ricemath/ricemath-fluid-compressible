"""Source register of the public functions (standard library only).

`--check` fails when the register, the method sections or a written file is wrong.
`--write` makes docs/bibliography/works.bib, docs/pages/bibliography.md, the `# References` part of
the rustdoc, the Sources line of docs/pages/functions.md and one line of README.md.
The tests are in tests/bibliography/. The form is in docs/bibliography/README.md.
"""

from __future__ import annotations

import re
import sys
import tomllib
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
RANK = {"none": 0, "via": 1, "direct": 2}
REF_HEAD = "/// # References"
SKIP_FILES = ("src/simd/",)


def slug(heading: str) -> str:
    """The anchor of a heading, as GitHub makes it."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def scan_file(text: str, rel: str, found: dict[str, str]) -> None:
    """Add the public functions of one source text to found."""
    owner = None
    for line in text.splitlines():
        if line.startswith(("mod tests", "#[cfg(test)]")):
            break
        m = re.match(
            r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*(?:where.*)?\{?\s*$", line
        )
        if m:
            owner = m.group(1)
        elif line.startswith(("impl", "}")):
            owner = None
        m = re.match(r"pub (?:const )?fn (\w+)", line)
        if m:
            found[m.group(1)] = rel
        m = re.match(r"    pub (?:const )?fn (\w+)", line)
        if m and owner:
            found[f"{owner}::{m.group(1)}"] = rel
    for m in re.finditer(r"^batch_relation!\(\s*(\w+),", text, re.MULTILINE):
        found[m.group(1)] = rel


def scan_src(root: Path) -> dict[str, str]:
    """Return each public function of src/ as name -> file (a method is Type::method)."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        if not rel.startswith(SKIP_FILES):
            scan_file(path.read_text(), rel, found)
    return found


def load(root: Path) -> dict:
    """Read the register files."""
    bib = root / "docs/bibliography"
    gaps = {}
    for line in (root / "docs/missing-citations.txt").read_text().splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {
        n.strip()
        for n in (bib / "first-gaps.txt").read_text().splitlines()
        if n.strip()
    }
    return {
        "works": tomllib.loads((bib / "works.toml").read_text()),
        "funcs": tomllib.loads((bib / "functions.toml").read_text()),
        "gaps": gaps,
        "first": first,
    }


def headings(root: Path, method: str, cache: dict) -> set[str] | None:
    """Return the anchors of the file that a method path names, or None when it is missing."""
    path = method.split("#", 1)[0]
    if path not in cache:
        file = root / path
        cache[path] = (
            {slug(h) for h in re.findall(r"^#+ (.+)$", file.read_text(), re.MULTILINE)}
            if file.is_file()
            else None
        )
    return cache[path]


def entry_for(name: str, funcs: dict) -> dict | None:
    """The entry of a function; Type::* covers the accessors of a type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def complete(name: str, reg: dict, root: Path, cache: dict, seen: tuple = ()) -> bool:
    """A function is complete as the task rule says."""
    e = entry_for(name, reg["funcs"])
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(e.get("of", ""), reg, root, cache, seen + (name,))
    if kind in ("definition", "derived"):
        method = e.get("method", "")
        hs = headings(root, method, cache) if method else None
        return bool(hs is not None and method.split("#", 1)[-1] in hs)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
        for r in e.get("refs", [])
    )


def work_faults(works: dict) -> list[str]:
    """Faults of the work records."""
    bad = []
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            bad.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        bad += [
            f"work {key}: write the field {f}"
            for f in ("authors", "title", "year", "checked")
            if f not in w
        ]
    return bad


def ref_faults(name: str, r: dict, works: dict) -> list[str]:
    """Faults of one ref of a function."""
    bad = []
    if r.get("work") not in works:
        bad.append(
            f"{name}: the ref names no work: {r.get('work')!r}; add it to works.toml"
        )
    if r.get("read") not in READS or r.get("role") not in ROLES:
        bad.append(
            f"{name}: a ref needs read in {sorted(READS)} and role in {sorted(ROLES)}"
        )
    if r.get("read") == "via" and r.get("via") not in works:
        bad.append(
            f"{name}: read = via needs `via` = the key of the work that was read"
        )
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") in (
        "",
        "missing",
    ):
        bad.append(f"{name}: a {r.get('read')} ref needs a locator")
    return bad


def entry_faults(
    name: str, e: dict, names: dict, works: dict, root: Path, cache: dict
) -> list[str]:
    """Faults of one entry of functions.toml."""
    bad = []
    if e.get("kind") not in KINDS:
        bad.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in names or e.get("refs"):
            bad.append(f"{name}: same-as needs `of` = a function of src/ and no refs")
        return bad
    method = e.get("method", "")
    if not method:
        bad.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
    else:
        hs = headings(root, method, cache)
        if hs is None or method.split("#", 1)[-1] not in hs:
            bad.append(f"{name}: the heading of {method} is missing; write the section")
    for r in e.get("refs", []):
        bad += ref_faults(name, r, works)
    return bad


def gap_faults(names: dict, reg: dict, root: Path, cache: dict) -> list[str]:
    """Faults between the gap lists and the completeness of the functions."""
    bad = []
    gaps = reg["gaps"]
    for name in sorted(names):
        if entry_for(name, reg["funcs"]) is None:
            continue
        done = complete(name, reg, root, cache)
        if name in gaps and done:
            bad.append(
                f"{name}: complete, so delete its line from missing-citations.txt"
            )
        if name not in gaps and not done:
            bad.append(
                f"{name}: not complete, so write its line in missing-citations.txt"
            )
    for name in sorted(gaps):
        if name not in reg["first"]:
            bad.append(
                f"{name}: in missing-citations.txt but not in first-gaps.txt; the list only gets shorter"
            )
        if name not in names:
            bad.append(f"{name}: a gap name that does not exist in src/")
    return bad


def exists(name: str, names: dict) -> bool:
    """True when a register name matches a function of src/."""
    base = name.split("::", maxsplit=1)[0]
    return name in names or (
        name.endswith("::*") and any(n.startswith(base + "::") for n in names)
    )


def check(root: Path, srcnames: dict[str, str] | None = None) -> list[str]:
    """Return the faults, each with the name and what to write."""
    reg = load(root)
    names = srcnames if srcnames is not None else scan_src(root)
    works, funcs, gaps = reg["works"], reg["funcs"], reg["gaps"]
    cache: dict = {}
    bad = work_faults(works)
    for name in sorted(names):
        if entry_for(name, funcs) is None and name not in gaps:
            bad.append(
                f"{name}: no entry in functions.toml; write one, or a line in missing-citations.txt"
            )
    for name in sorted(funcs):
        if exists(name, names):
            bad += entry_faults(name, funcs[name], names, works, root, cache)
        else:
            bad.append(f"{name}: the function does not exist in src/; delete the entry")
    bad += gap_faults(names, reg, root, cache)
    bad += spec_faults(root, works, funcs)
    if not bad:
        bad += differences(root, reg, names, cache)
    return bad


def spec_faults(root: Path, works: dict, funcs: dict) -> list[str]:
    """A spec citation with `work:` may not say more than the register."""
    bad = []
    for spec in sorted((root / "spec").glob("*.yaml")):
        for m in re.finditer(
            r"^  - source: .*\n(?:    .*\n)*", spec.read_text(), re.MULTILINE
        ):
            block = m.group(0)
            w = re.search(r"^    work: (\S+)", block, re.MULTILINE)
            r = re.search(r"^    read: (\S+)", block, re.MULTILINE)
            if not w:
                continue
            best = max(
                (
                    RANK.get(ref.get("read"), 0)
                    for e in funcs.values()
                    for ref in e.get("refs", [])
                    if ref.get("work") == w.group(1)
                ),
                default=-1,
            )
            if w.group(1) not in works or best < 0:
                bad.append(f"{spec.name}: work {w.group(1)} is not in the register")
            elif r and RANK.get(r.group(1), 0) > best:
                bad.append(
                    f"{spec.name}: read {r.group(1)} says more than the register for {w.group(1)}"
                )
    return bad


def cite(w: dict) -> str:
    """One line that cites a work."""
    parts = [", ".join(w["authors"]), f"{w['title']} ({w['year']})"]
    for k in (
        "container",
        "volume",
        "issue",
        "pages",
        "publisher",
        "edition",
        "doi",
        "url",
    ):
        if k in w:
            parts.append(f"{k} {w[k]}")
    return ". ".join(parts)


def bibtex(key: str, w: dict) -> str:
    """One BibTeX record."""
    kind = {"paper": "article", "book": "book", "report": "techreport"}.get(
        w["kind"], "misc"
    )
    lines = [f"@{kind}{{{key},", f"  author = {{{' and '.join(w['authors'])}}},"]
    lines += [f"  title = {{{w['title']}}},", f"  year = {{{w['year']}}},"]
    names = (
        ("container", "journal"),
        ("volume", "volume"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("doi", "doi"),
        ("url", "url"),
    )
    lines += [f"  {b} = {{{w[k]}}}," for k, b in names if k in w]
    return "\n".join(lines) + "\n}\n"


READ_WORDS = {
    "direct": "the author of the register read it",
    "via": "taken from another work that was read",
    "none": "nobody read it; the work is named only",
}


def ref_lines(e: dict, works: dict, reason: str | None) -> list[str]:
    """The plain lines about the sources of one function."""
    kind = e.get("kind")
    if kind == "same-as":
        out = [f"Same method as `{e['of']}`."]
    elif kind in ("derived", "definition"):
        out = [f"Kind: {kind}. Derivation or definition: `{e['method']}`."]
    else:
        out = [f"Kind: {kind}. Method: `{e['method']}`."]
    for r in e.get("refs", []):
        w = works[r["work"]]
        out.append(
            f"{r['role']}: {w['authors'][0]}, {w['title']} ({w['year']}); locator {r['locator']}; "
            f"read: {READ_WORDS[r['read']]}."
        )
    if reason:
        out.append(f"Gap: {reason}.")
    return out


def rustdoc(lines: list[str], n: str, text: list[str]) -> None:
    """Set the References block in the doc comment of the function n (in place)."""
    idx = next(
        (i for i, ln in enumerate(lines) if re.match(rf"pub (const )?fn {n}\b", ln)),
        None,
    )
    if idx is None:
        return
    end = idx
    while end > 0 and lines[end - 1].lstrip().startswith("#["):
        end -= 1
    start = end
    while start > 0 and lines[start - 1].startswith("///"):
        start -= 1
    block = lines[start:end]
    if REF_HEAD in block:
        block = block[: block.index(REF_HEAD)]
        while block and block[-1] == "///":
            block.pop()
    if block:
        lines[start:end] = (
            block + ["///", REF_HEAD, "///"] + ["/// - " + t for t in text]
        )


def readme_text(root: Path, line: str) -> str:
    """The README with the register line set."""
    readme = (root / "README.md").read_text()
    if re.search(r"^Source register: .*$", readme, re.MULTILINE):
        return re.sub(
            r"^Source register: .*$", lambda _m: line, readme, flags=re.MULTILINE
        )
    return readme.replace(
        "\n\n## Release notes", "\n" + line + "\n\n## Release notes", 1
    )


def functions_page(text: str, names: dict, reg: dict) -> str:
    """The functions page with a Sources line for each function."""
    for n in names:
        e = entry_for(n, reg["funcs"])
        m = re.search(
            rf"^### {re.escape(n)}\n(.*?)(?=^### |^## |\Z)",
            text,
            re.MULTILINE | re.DOTALL,
        )
        if e is None or "::" in n or not m:
            continue
        src = " ".join(ref_lines(e, reg["works"], reg["gaps"].get(n)))
        body = re.sub(r"\n\*\*Sources:\*\* [^\n]*\n", "\n", m.group(1)).rstrip("\n")
        body += f"\n\n**Sources:** {src}\n\n"
        text = text[: m.start(1)] + body + text[m.end(1) :]
    return text


def bibliography_page(works: dict, funcs: dict) -> str:
    """The text of docs/pages/bibliography.md."""
    users: dict[str, list[tuple[str, str]]] = {k: [] for k in works}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            users[r["work"]].append((n, r["read"]))
    page = [
        "# Bibliography",
        "",
        "Written by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    for k, w in sorted(works.items()):
        page += [f"## {k}", "", cite(w) + f". Checked: {w['checked']}.", ""]
        page += [f"- `{n}`: {READ_WORDS[rd]}" for n, rd in sorted(users[k])]
        page.append("")
    return "\n".join(page)


def rustdoc_files(root: Path, reg: dict, names: dict[str, str]) -> dict[str, str]:
    """Return src path -> text with the References blocks set."""
    bymod: dict[str, list[str]] = {}
    for n, f in names.items():
        if entry_for(n, reg["funcs"]) is not None and "::" not in n:
            bymod.setdefault(f, []).append(n)
    out = {}
    for f, ns in bymod.items():
        lines = (root / f).read_text().split("\n")
        for n in ns:
            e = entry_for(n, reg["funcs"])
            if e is not None:
                rustdoc(lines, n, ref_lines(e, reg["works"], reg["gaps"].get(n)))
        out[f] = "\n".join(lines)
    return out


def outputs(
    root: Path, reg: dict, names: dict[str, str], cache: dict
) -> dict[str, str]:
    """Return path -> new text of each written file."""
    works, funcs = reg["works"], reg["funcs"]
    head = "% Written by tools/bibliography.py --write.\n"
    out: dict[str, str] = {
        "docs/bibliography/works.bib": head
        + "\n".join(starmap(bibtex, sorted(works.items()))),
        "docs/pages/bibliography.md": bibliography_page(works, funcs),
    }
    done = sum(1 for n in names if complete(n, reg, root, cache))
    line = (
        f"Source register: {done} of {len(names)} public functions have a complete source or "
        "derivation; the others are in docs/missing-citations.txt. "
        "See [the bibliography](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/bibliography.md)."
    )
    out["README.md"] = readme_text(root, line)
    fpath = root / "docs/pages/functions.md"
    if fpath.is_file():
        out["docs/pages/functions.md"] = functions_page(fpath.read_text(), names, reg)
    out.update(rustdoc_files(root, reg, names))
    return out


def differences(root: Path, reg: dict, names: dict[str, str], cache: dict) -> list[str]:
    """Return a fault for each written file that differs from the --write result."""
    return [
        f"{p}: differs from what --write gives; run python3 -I tools/bibliography.py --write"
        for p, text in outputs(root, reg, names, cache).items()
        if not (root / p).is_file() or (root / p).read_text() != text
    ]


def write(root: Path) -> None:
    """Write every generated file."""
    reg = load(root)
    for p, text in outputs(root, reg, scan_src(root), {}).items():
        (root / p).write_text(text)


def main(argv: list[str]) -> int:
    """Entry point."""
    if "--write" in argv:
        write(ROOT)
        return 0
    if "--check" in argv:
        bad = check(ROOT)
        for b in bad:
            print(f"bibliography: {b}", file=sys.stderr)
        if not bad:
            print("bibliography: ok")
        return 1 if bad else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
