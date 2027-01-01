# Assistant function descriptions

`functions.json` describes the 50 plain functions exported by the root Python package.
The public functions of its separate submodules are outside this root-package catalog.
The `_f32` functions are forms of these entries. The catalog names only forms that the
Python package exports; uncertainty dispatch on ordinary arguments adds no named form.
Spreadsheet aliases use the `COMPRESSIBLE` namespace shown in the spreadsheet source.

Input and output meanings follow `docs/pages/functions.md`. `1` means a pure number;
`rad` means radians. Branch codes follow the Python and C interfaces: 0 selects
subsonic or weak, and 1 selects supersonic or strong. Each entry answers a question
about its stated output with one call, so `whole_task` is true.

The source labels follow the function register and the corresponding method sections.
`derivation` points to the derivation in `docs/methods/`; `definition` points to the
relation or procedure defined there. A work key refers to `docs/bibliography/works.toml`.
The Fanno friction parameter and its numerical inverses use `definition`: their method
sections define the equations or procedures, and their register entries explicitly
retain missing source citations. This catalog does not close those citation gaps or
claim that NACA Report 1135 supplies a Fanno relation.

Examples use gamma 1.4 and Mach 2 where applicable. Other arguments exercise interior
points on the documented domains. Results come from the installed implementation,
not from typed reference values or independent validation fixtures.

Run from the repository root with the compiled C library available:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidcompressible --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidcompressible --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidcompressible
PYTHONPATH=python node tests/assistant.mjs
```

`--write` refreshes example results and the identical package resource. Each function
occupies one JSON line to keep the two copies within the task line limit. The gate
also runs the Node scenarios against its installed wheel. They open `assistant.json`
through `importlib.resources.files`, compare its bytes, and check compiled export
coverage. Maturin and the offline wheel builder both include the resource.
