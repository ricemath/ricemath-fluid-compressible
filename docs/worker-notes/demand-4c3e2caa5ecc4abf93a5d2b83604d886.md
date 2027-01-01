Plan: add python/tests/test_examples_page.py running each Python block of docs/pages/examples.md and comparing printed output with the page result; check gate picks up python/tests/; changelog line.
- 20:39 wrote python/tests/test_examples_page.py; building pyo3 in background; next: gate list line 819, run test, changelog
- 20:40 gate list updated, tests pass (4), changelog added; test_readme sections failure is pre-existing (Numbers with uncertainty section), not mine
