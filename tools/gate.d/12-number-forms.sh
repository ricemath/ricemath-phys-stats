python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
# Build the small binding for this focused test; the ordinary wasm step reuses the output.
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm target/wasm/
node --test wasm/tests/number_forms.mjs
