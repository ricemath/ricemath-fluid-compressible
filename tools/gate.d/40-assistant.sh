step "Assistant descriptions: coverage, examples, search and package resource"
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidcompressible --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidcompressible
PYTHONPATH=python node tests/assistant.mjs
# Check the installed wheel as well as the source package, including compiled exports.
env -u PYTHONPATH -u RICEMATH_FLUID_COMPRESSIBLE_LIB \
  ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" node tests/assistant.mjs
