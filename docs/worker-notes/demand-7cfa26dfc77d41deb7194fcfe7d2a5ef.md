This attempt fixes the reported type and complexity findings in the existing WebAssembly number-form generator.
Keep the generated JavaScript, declarations and examples identical while splitting generation into focused helpers.
Validate with generator freshness, focused Node tests and the applicable lint checks; the full gate is reserved for merge tests.
Reproduced both Pyright errors, extracted namespace selection, checked C signature lookup, row rendering and example rendering; generator freshness, Pyright and strict Ruff now pass with unchanged generated output.
