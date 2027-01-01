python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
# The wasm gate step builds the module before running these runtime tests.
