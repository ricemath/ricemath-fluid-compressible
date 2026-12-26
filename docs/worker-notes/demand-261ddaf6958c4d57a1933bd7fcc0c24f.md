
- Resuming to fix post-check lint/complexity findings in tools/check_workflow_lines.py (EXE001, C901, SIM102, complexipy, FURB108).
- Refactored tools/check_workflow_lines.py: extracted _check_one_line_key and _StepTracker, made executable, combined nested ifs, used `in (-1, indent)`. Verified `python3 tools/check_workflow_lines.py` passes on 9 workflow files.
