Implement JavaScript number forms through the existing binding generator and table.
Preserve current plain bindings and generated fixtures; add focused coverage and edge tests.
Run affected generation, language coverage, lint and binding checks; leave the whole gate to the factory.
Read binding groups and existing generators; prerequisites exist. Implementing generated additions while retaining all plain calls.
Added a failing number-form smoke test and began table-driven generation. Adjusting declaration parsing for multiline signatures before adding the shared runtime.
Generated all existing scalar and record bindings. Example/edge tests reached independent table coverage; adding documented omissions, Excel reasons, and gate checks.
Focused number-form and declaration tests pass. Running original fixture replay, measured/pipe/nozzle checks, workspace fmt/clippy, and lint scripts; tightening wasm ratio coverage so future missing forms cannot hide behind deferred-language rules.
All 13,262 original fixture rows retain equal bits; measured, pipe and nozzle/pipeline tests pass. fmt/clippy and lint policy checks passed. Updating existing README member selection for the new forms, then rerunning integration checks.
README and Excel compatibility checks exposed an overly broad suffix filter; corrected it to retain existing plain names ending in Ratio. Global prettier/eslint are absent or outdated; locating the configured tool installation.
README (5 tests), language coverage (7 tests), all Excel tests (66), and offline npm package tests (8) pass. Located gate-configured JavaScript tools and rerunning strict lint/types with them.
Implementation is complete: generated F32/Ratio bindings and types, exact bigint arithmetic, checked rounded conversions, documented omissions, compatibility tests and gate part are written. Focused tests and required linters passed; the full gate remains reserved for factory execution.
