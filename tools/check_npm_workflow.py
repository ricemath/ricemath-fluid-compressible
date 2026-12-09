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

DEFAULT = ".github/workflows/npm.yml"
PIN = re.compile(r"^\s*(?:-\s*)?uses:\s*[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[a-fA-F0-9]{40}\b")
USES = re.compile(r"^\s*(?:-\s*)?uses:")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")


def job_blocks(lines):
    """Return {job name: (first line index, last line index)} under `jobs:`."""
    blocks = {}
    in_jobs = False
    current = None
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


def check(text, name="npm.yml"):
    """Return a list of 'file:line: rule' errors. Empty when the file passes."""
    errors = []
    lines = text.split("\n")
    where = lambda n: f"{name}:{n + 1}"

    # Rule 3: tag pattern is npm-v* only.
    tag_lines = [i for i, l in enumerate(lines) if re.match(r"^\s*tags:", l)]
    if not tag_lines:
        errors.append(f"{name}:1: rule 3: no `tags:` trigger; the tag pattern must be npm-v*")
    for i in tag_lines:
        if not re.search(r"""['"]?npm-v\*['"]?\s*[\],]?\s*$""", lines[i]) or "npm-v*" not in lines[i]:
            errors.append(f"{where(i)}: rule 3: the tag pattern is not npm-v*")

    # Rule 4: tag/version check.
    if not re.search(r"npm-v\$version|npm-v\$\{version\}", text) or "package.json" not in text:
        errors.append(f"{name}:1: rule 4: the tag/version check is missing")

    # Rule 5: manual dry run.
    if not re.search(r"npm publish --dry-run --access public", text):
        errors.append(f"{name}:1: rule 5: a manual run must run `npm publish --dry-run --access public`")

    # Rule 6: every action pinned by a 40-character sha.
    for i, l in enumerate(lines):
        if USES.match(l) and not PIN.match(l):
            errors.append(f"{where(i)}: rule 6: action is not pinned by a 40-character sha")

    # Rules 1 and 2: every real publish sits in a tag-only job with environment npm.
    blocks = job_blocks(lines)
    for job, (start, end) in blocks.items():
        body = lines[start:end + 1]
        job_if = " ".join(l for l in body[:12] if re.match(r"^    if:", l))
        has_env = any(re.match(r"^    environment:\s*npm\s*$", l) for l in body)
        tag_only = "github.ref_type == 'tag'" in job_if and "npm-v" in job_if
        for offset, l in enumerate(body):
            if PUBLISH.search(l) and "--dry-run" not in l:
                i = start + offset
                if not tag_only:
                    errors.append(
                        f"{where(i)}: rule 1: `npm publish` without --dry-run can run on "
                        "workflow_dispatch (job needs `if:` for an npm-v tag only)")
                if not has_env:
                    errors.append(f"{where(i)}: rule 2: the publish job has no `environment: npm`")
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


def self_test():
    failures = []
    good = check(SELF_GOOD, "good.yml")
    if good:
        failures.append(f"good file rejected: {good}")

    cases = {
        "dispatch publish": (
            SELF_GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                              "").replace("    environment: npm\n", "")
                     .replace("    needs: build\n", "    needs: build\n    # no if\n"),
            "rule 1",
        ),
        "no environment": (SELF_GOOD.replace("    environment: npm\n", ""), "rule 2"),
        "tag pattern": (SELF_GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "rule 3"),
        "no version check": (SELF_GOOD.replace("npm-v$version", "x").replace("package.json", "pj"), "rule 4"),
        "unpinned action": (
            SELF_GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                              "actions/checkout@v4"),
            "rule 6",
        ),
    }
    for label, (text, rule) in cases.items():
        errs = check(text, "bad.yml")
        if not any(rule in e and e.startswith("bad.yml:") for e in errs):
            failures.append(f"{label}: expected {rule} with file and line, got {errs}")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: good file passes, each bad case fails")
    return 0


def main(argv):
    if argv[1:2] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT
    with open(path, encoding="utf-8") as handle:
        errors = check(handle.read(), path)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"npm workflow: {path} publishes only on npm-v tags from environment npm")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
