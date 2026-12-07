# demand-318acfb69fac45acb332d6cd1cacac28

Review finding: gate fails on `python/setup.py: Python inline suppression is forbidden` (a `# noqa: S603`).
Plan: remove the inline suppression, check ruff still passes, run tools/gate.sh to GATE GREEN with wheel step not SKIPPED.

- Removed `# noqa: S603` from python/setup.py; next: run the gate.
