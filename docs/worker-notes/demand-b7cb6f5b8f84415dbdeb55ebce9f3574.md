I will inspect the existing Excel documentation and the retained documentation-link failure.
I will preserve the task criteria and restrict implementation changes to the named files.
I will reproduce the focused failure, correct its cause, and run tools/gate.sh.
I will record validation results and any remaining blocker here.
Reproduced guide_and_readme_links_resolve_to_files: README points to the missing docs/excel.md; the example exists but its documentation test is absent. I will restore both missing files and leave the existing README bullet intact.
Added five Node documentation checks and confirmed they fail while the guide is absent. Building the wasm module so the guide output can be captured from the real example rather than typed.
