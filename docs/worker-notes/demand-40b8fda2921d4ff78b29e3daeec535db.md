I will inspect the four generated metadata files and check repository references.
I will remove only those tracked files and add the Python egg-info ignore rule.
I will verify the index, ignore behavior, and focused repository checks without running the long full gate.
Repository search found no script, test, workflow, or registry reference to the four generated files; REUSE.toml is absent.
The root ignore rule is in place, and all four tracked files are removed from the working tree.
Next I will verify deletion and ignore behavior, then report focused checks; the full gate exceeds session budget.
Final verification passed: git no longer tracks the four paths, gitignore matches egg-info output, and git diff --check is clean.
