"""Check .github/workflows/npm.yml: a publish happens only on purpose.

Rules:
1. A step that runs `npm publish` without `--dry-run` must sit in a job that
   starts only for a tag (`github.ref_type == 'tag'`) named `npm-v`.
2. That publish job has `environment: npm`.
3. The tag pattern is `npm-v*`.
4. The tag/version check is present: the tag must equal `npm-v` + the "version"
   of wasm/js/package.json.
5. A manual run runs `npm publish --dry-run --access public` in wasm/js.
6. Every `uses:` line pins an action by a 40-character commit sha (reused from
   tools/check_action_pins.py).

Standard library only, no network. Usage:
  python3 tools/check_npm_workflow.py [FILE]     (default .github/workflows/npm.yml)
  python3 tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_action_pins import pin_errors  # reuse: the one sha-pin rule for all workflows

DEFAULT = ".github/workflows/npm.yml"
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_PATTERN = re.compile(r"""tags:\s*\[?\s*['"]?npm-v\*['"]?""")


def job_blocks(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, last line index)} under `jobs:`."""
    starts = [(i, m.group(1)) for i, line in enumerate(lines)
              if (m := re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line))]
    jobs_at = next((i for i, line in enumerate(lines) if line.startswith("jobs:")), -1)
    blocks: dict[str, tuple[int, int]] = {}
    for n, (index, name) in enumerate(starts):
        if index > jobs_at:
            end = starts[n + 1][0] - 1 if n + 1 < len(starts) else len(lines) - 1
            blocks[name] = (index, end)
    return blocks


def check(text: str, name: str = "npm.yml") -> list[str]:
    """Return a list of 'file:line: rule' errors. Empty when the file passes."""
    lines = text.split("\n")
    errors: list[str] = []
    if not any(TAG_PATTERN.search(line) for line in lines):
        errors.append(f"{name}:1: rule 3: the tag pattern is not npm-v*")
    if "package.json" not in text or not re.search(r"npm-v\$(\{version\}|version)", text):
        errors.append(f"{name}:1: rule 4: the tag/version check is missing")
    if "npm publish --dry-run --access public" not in text:
        errors.append(f"{name}:1: rule 5: a manual run must run "
                      "`npm publish --dry-run --access public`")
    errors += [f"{err} (rule 6)" for err in pin_errors(name, text)]
    for start, end in job_blocks(lines).values():
        body = lines[start:end + 1]
        job_if = " ".join(line for line in body[:12] if line.startswith("    if:"))
        tag_only = "github.ref_type == 'tag'" in job_if and "npm-v" in job_if
        has_env = any(re.match(r"^    environment:\s*npm\s*$", line) for line in body)
        for offset, line in enumerate(body):
            if not PUBLISH.search(line) or "--dry-run" in line:
                continue
            where = f"{name}:{start + offset + 1}"
            if not tag_only:
                errors.append(f"{where}: rule 1: `npm publish` without --dry-run can run "
                              "on workflow_dispatch (job needs `if:` for an npm-v tag only)")
            if not has_env:
                errors.append(f"{where}: rule 2: the publish job has no `environment: npm`")
    return errors


SHA = "11bd71901bbe5b1630ceea73d27597364c9af683"
SELF_GOOD = f"""name: npm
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
      - uses: actions/checkout@{SHA} # v4.2.2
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
DISPATCH_PUBLISH = SELF_GOOD.replace(
    "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "").replace(
    "    environment: npm\n", "")
CASES = {
    "dispatch publish": (DISPATCH_PUBLISH, "rule 1"),
    "no environment": (SELF_GOOD.replace("    environment: npm\n", ""), "rule 2"),
    "tag pattern": (SELF_GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "rule 3"),
    "no version check": (SELF_GOOD.replace("npm-v$version", "x").replace("package.json", "pj"),
                         "rule 4"),
    "unpinned action": (SELF_GOOD.replace(f"@{SHA} # v4.2.2", "@v4"), "rule 6"),
}


def self_test() -> int:
    """Run the good file and each bad case. Return 0 when all pass."""
    failures = [f"good file rejected: {check(SELF_GOOD, 'good.yml')}"] if check(
        SELF_GOOD, "good.yml") else []
    for label, (text, rule) in CASES.items():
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
