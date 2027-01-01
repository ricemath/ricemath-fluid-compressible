step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/wasm/gen_number_forms.py --check
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
node wasm/tests/number_forms.mjs "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm"
