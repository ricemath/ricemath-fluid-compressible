"""Check .github/workflows/npm.yml: a publish happens only on purpose.

Rules:
1. A step that runs `npm publish` without `--dry-run` must sit in a job that
   runs only on a tag (`github.ref_type == 'tag'`), that starts only for an
   `npm-v` tag, and that has `environment: npm`. Otherwise it can run on
   workflow_dispatch.
2. The publish job has `environment: npm`.
3. The tag pattern is `npm-v*`.
4. The tag/version check is present: the tag must equal `npm-v` + the "version"
   of wasm/js/package.json.
5. A manual run runs `npm publish --dry-run --access public` in wasm/js.
6. Every `uses:` line pins an action by a 40-character commit sha.

Standard library only, no network. Usage:
  python3 tools/check_npm_workflow.py [FILE]     (default .github/workflows/npm.yml)
  python3 tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
PIN = re.compile(r"^\s*(?:-\s*)?uses:\s*[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[a-fA-F0-9]{40}\b")
USES = re.compile(r"^\s*(?:-\s*)?uses:")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_KEY = re.compile(r"^\s*tags:")
TAG_PATTERN = re.compile(r"""['"]?npm-v\*['"]?\s*[\],]?\s*$""")
VERSION_CHECK = re.compile(r"npm-v\$version|npm-v\$\{version\}")


def job_blocks(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, last line index)} under `jobs:`."""
    blocks: dict[str, tuple[int, int]] = {}
    in_jobs = False
    current: tuple[str, int] | None = None
    for index, line in enumerate(lines):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if not in_jobs:
            continue
        if re.match(r"^\S", line):
            break
        match = JOB.match(line)
        if match:
            if current is not None:
                blocks[current[0]] = (current[1], index - 1)
            current = (match.group(1), index)
    if current is not None:
        blocks[current[0]] = (current[1], len(lines) - 1)
    return blocks


def _check_tags(lines: list[str], name: str) -> list[str]:
    """Rule 3: the tag pattern is npm-v* only."""
    tag_lines = [i for i, line in enumerate(lines) if TAG_KEY.match(line)]
    if not tag_lines:
        return [f"{name}:1: rule 3: no `tags:` trigger; the tag pattern must be npm-v*"]
    return [
        f"{name}:{i + 1}: rule 3: the tag pattern is not npm-v*"
        for i in tag_lines
        if "npm-v*" not in lines[i] or not TAG_PATTERN.search(lines[i])
    ]


def _check_manual_and_version(text: str, name: str) -> list[str]:
    """Rules 4 and 5: the tag/version check and the manual dry run."""
    errors: list[str] = []
    if not VERSION_CHECK.search(text) or "package.json" not in text:
        errors.append(f"{name}:1: rule 4: the tag/version check is missing")
    if "npm publish --dry-run --access public" not in text:
        errors.append(
            f"{name}:1: rule 5: a manual run must run `npm publish --dry-run --access public`"
        )
    return errors


def _check_pins(lines: list[str], name: str) -> list[str]:
    """Rule 6: every action is pinned by a 40-character commit sha."""
    return [
        f"{name}:{i + 1}: rule 6: action is not pinned by a 40-character sha"
        for i, line in enumerate(lines)
        if USES.match(line) and not PIN.match(line)
    ]


def _check_publish_jobs(lines: list[str], name: str) -> list[str]:
    """Rules 1 and 2: every real publish sits in a tag-only job with environment npm."""
    errors: list[str] = []
    for start, end in job_blocks(lines).values():
        body = lines[start : end + 1]
        job_if = " ".join(line for line in body[:12] if re.match(r"^    if:", line))
        has_env = any(re.match(r"^    environment:\s*npm\s*$", line) for line in body)
        tag_only = "github.ref_type == 'tag'" in job_if and "npm-v" in job_if
        for offset, line in enumerate(body):
            if not PUBLISH.search(line) or "--dry-run" in line:
                continue
            where = f"{name}:{start + offset + 1}"
            if not tag_only:
                errors.append(
                    f"{where}: rule 1: `npm publish` without --dry-run can run on "
                    "workflow_dispatch (job needs `if:` for an npm-v tag only)"
                )
            if not has_env:
                errors.append(f"{where}: rule 2: the publish job has no `environment: npm`")
    return errors


def check(text: str, name: str = "npm.yml") -> list[str]:
    """Return a list of 'file:line: rule' errors. Empty when the file passes."""
    lines = text.split("\n")
    errors: list[str] = []
    errors += _check_tags(lines, name)
    errors += _check_manual_and_version(text, name)
    errors += _check_pins(lines, name)
    errors += _check_publish_jobs(lines, name)
    return errors


SELF_GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then exit 1; fi
      - if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> int:
    """Run the good file and each bad case. Return 0 when all pass."""
    failures: list[str] = []
    good = check(SELF_GOOD, "good.yml")
    if good:
        failures.append(f"good file rejected: {good}")

    cases = {
        "dispatch publish": (
            SELF_GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
            ).replace("    environment: npm\n", ""),
            "rule 1",
        ),
        "no environment": (SELF_GOOD.replace("    environment: npm\n", ""), "rule 2"),
        "tag pattern": (SELF_GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "rule 3"),
        "no version check": (
            SELF_GOOD.replace("npm-v$version", "x").replace("package.json", "pj"),
            "rule 4",
        ),
        "unpinned action": (
            SELF_GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            "rule 6",
        ),
    }
    for label, (text, rule) in cases.items():
        errs = check(text, "bad.yml")
        if not any(rule in err and err.startswith("bad.yml:") for err in errs):
            failures.append(f"{label}: expected {rule} with file and line, got {errs}")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: good file passes, each bad case fails")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named in argv, or run the self-test."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(Path(path).read_text(encoding="utf-8"), path)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"npm workflow: {path} publishes only on npm-v tags from environment npm")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
