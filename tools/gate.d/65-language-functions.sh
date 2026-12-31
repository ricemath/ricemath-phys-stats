step "language parity: each language has each function of the C header; the library exports the header names"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_phys_stats_capi.so
