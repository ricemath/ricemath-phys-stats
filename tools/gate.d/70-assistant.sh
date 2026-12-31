step "assistant catalogue: public functions, live examples, search questions and package resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" python3 tools/check_assistant.py pyrmathphysstats --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" python3 tools/check_assistant.py pyrmathphysstats
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_assistant.py
if [ -x target/wheel-venv/bin/python ]; then
    (
        cd target/wheel-run
        unset RICEMATH_PHYS_STATS_LIB PYTHONPATH
        PYTHONDONTWRITEBYTECODE=1 "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$OLDPWD/python/tests/test_assistant.py"
    )
fi
