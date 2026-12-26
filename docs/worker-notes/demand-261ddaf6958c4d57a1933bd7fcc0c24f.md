# Worker notes for demand-261ddaf6958c4d57a1933bd7fcc0c24f

Goal: Fix invalid YAML in `.github/workflows/c-release.yml` (and any other `.github/workflows/*.yml` with the same fault), and add `tools/check_workflow_lines.py` (or extend an existing workflow check) called from `tools/gate.sh`.
Plan:
1. Inspect `.github/workflows/*.yml`, `tools/` for existing workflow checks, and `tools/gate.sh`.
2. Fix `c-release.yml` and any other affected workflow files.
3. Implement the workflow line check and wire it into `tools/gate.sh`.
4. Verify with Python YAML/syntax checks, test the check on old vs new text, and commit.
- Fixed `.github/workflows/c-release.yml` line 231 (`run: |` block scalar).
- Verified all 9 `.github/workflows/*.yml` files parse cleanly with `yaml.safe_load`.
- Added `tools/check_workflow_lines.py` (Python stdlib only) and wired it into `tools/gate.sh`.
- Verified `tools/check_workflow_lines.py` fails on the old `c-release.yml` (exit 1, line 231) and passes on all 9 current workflow files (exit 0).
- Committing all changes.
