step "basics: self-test and check of the small rules"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
LIB_NAME=ricemath_fluid_compressible_capi
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fluid-compressible-capi "$BASICS_DIR/sbom.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$BASICS_DIR/sbom.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/lib${LIB_NAME}.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" "$LIB_NAME"
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs "$LIB_NAME"
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs "$LIB_NAME") -lm -o "$BASICS_DIR/example"
LD_LIBRARY_PATH="$BASICS_DIR/pkg/lib" "$BASICS_DIR/example" > /dev/null
