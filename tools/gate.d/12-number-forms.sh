step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
step "Python number forms: register coverage and boundary cases"
env PYTHONPATH="$PWD/python" \
  RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  timeout 60 python3 -m pytest -q -p no:cacheprovider --import-mode=importlib \
  python/tests/test_number_forms.py
step "Installed Python number forms: compiled backend and form parity"
env -u PYTHONPATH -u RICEMATH_FLUID_COMPRESSIBLE_LIB \
  timeout 60 "$PWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
  --import-mode=importlib python/tests/test_number_forms.py
step "WASM number forms: generator, build and parity"
python3 -I tools/wasm/gen_number_forms.py --check
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
node wasm/tests/number_forms.mjs "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm"
