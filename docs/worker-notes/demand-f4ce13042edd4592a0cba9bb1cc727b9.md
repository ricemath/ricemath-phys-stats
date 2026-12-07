# Worker notes: PHYSSTAT-PYTHON-PYO3-PYRMPHYSSTATS-1

Plan: new cargo package python/pyo3 (cdylib, pyo3 abi3-py311, module pyrmphysstats._native_pyo3) with
exception classes mirroring python/pyrmphysstats/_errors.py and a status->class map; root Cargo.toml
gets only `exclude = ["python/pyo3"]`; plain pytest test in python/tests (owner rule: no pytest-bdd);
gate step for the pyo3 build. First check pyo3 is in the offline cargo cache.

- turn 4: read AGENTS.md, _errors.py, _native.py, Cargo.toml.
