step "repository basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list (SBOM) and pkg-config file of the archive"
mkdir -p target/capi
BASICS_DIR=$(mktemp -d target/capi/basics.XXXXXX)
python3 -I tools/make_sbom.py ricemath-phys-stats-capi "$BASICS_DIR/capi.cdx.json"
python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); assert d["bomFormat"] == "CycloneDX" and d["components"], d' "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/libricemath_phys_stats_capi.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_phys_stats_capi
PKG_CONFIG_PATH="$PWD/$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --exists ricemath_phys_stats_capi
BASICS_FLAGS=$(PKG_CONFIG_PATH="$PWD/$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_phys_stats_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $BASICS_FLAGS -Wl,-rpath,"$PWD/$BASICS_DIR/pkg/lib" -o "$BASICS_DIR/example-pkg"
"$BASICS_DIR/example-pkg" > "$BASICS_DIR/example-pkg.txt"
cmp "$BASICS_DIR/example-pkg.txt" target/capi/example-shared.txt
