step "language functions: mutation checks, coverage and C shared library exports"
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py
node --test tests/language_functions.mjs
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fluid_compressible_capi.so
