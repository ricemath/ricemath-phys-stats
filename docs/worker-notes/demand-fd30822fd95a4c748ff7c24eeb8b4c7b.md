Fix: ruff E501+C901 in tools/gen_capi.py (unlisted in ruff baseline).
Split functions() into export_declarations/extern_declaration, wrapped long comment. Header output unchanged.
Verified: ruff clean, gen_capi --check CURRENT, check_lints.py ok.
