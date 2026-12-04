Review MATLAB documentation/package changes for the reported 428-line budget failure.
Reduce duplication within the authorized MATLAB files; preserve package and documentation checks.
Run focused Octave tests, then the declared project gate; leave git writes to the launcher.
Confirmed 428 lines counts documentation too (220 docs + 207 MATLAB/package + README). Reduce prose while preserving API table and checked example.
Focused documentation and package tests pass in 1.719 seconds. Condensed documentation prose; preserved table, example, commands, and tests.
Documentation reduced below total budget without altering MATLAB behavior. Starting full gate, including all Octave tests.
Full gate blocked by existing tests/oracle_density.rs failure: mock mpmath lacks mpf. No protected file changed; running complete MATLAB checks separately.
