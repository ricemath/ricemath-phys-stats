# Milestone PHYSSTAT-MS-RELEASE-1e274405: Release: the next version

- PHYSSTAT-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 08d00e3c66b6fc9b111934054fc6a7e2708f6ed0
- PHYSSTAT-PYTHON-PYO3-PYRMPHYSSTATS | Python pyrmphysstats by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - PHYSSTAT-PYTHON-PYO3-PYRMPHYSSTATS-1 | pyo3 crate python/pyo3 with module pyrmphysstats._native_pyo3 and the exception classes of _errors.py | 2060f7848e30c06c1b8bfd35a0febcdd6ad6ed38
    - PHYSSTAT-PYTHON-WHEEL-PYRMPHYSSTATS | Python wheel pyrmphysstats: the Rust C library inside a platform wheel, import package pyrmphysstats, gate step, wheel workflow | 111eff51e526133b018985d9ba80ac8b036a9893
  - PHYSSTAT-PYTHON-PYO3-PYRMPHYSSTATS-2 | pyo3 functions with the ctypes names, signatures and defaults; __init__ selects pyo3; .pyi stubs updated | 898134267026235964a2610d4d5ff36e88880cae
  - PHYSSTAT-PYTHON-PYO3-PYRMPHYSSTATS-3 | pyo3 replay with equal bits, maturin wheel build, wheels.yml with maturin-action, gate wheel step and docs/python.md | 38e18a8c1edb2905d164304cee88ab615e328bca
- PHYSSTAT-README-PROGRESS-20261207-1937 | Update factory progress in README | 72b736b646b2a93e24a8b664d26c667d87b1b5f5
- PHYSSTAT-SVERIF-4-RECHECK-2 | Physstats SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | 526395111813b7671673d316ea7fba861e867072
  - PHYSSTAT-SVERIF-FIX-R2-1-CROSS-BINDING-EQUALITY | Physstats SVERIF fix R2 1: bit equality of all bindings on fresh points | 980c8fc93dfa900f5069b87cf3e010826949eb3f
  - PHYSSTAT-SVERIF-FIX-R2-2-ORACLE-DIFF-AND-TOLERANCES | Physstats SVERIF fix R2 2: oracle regeneration diff and tolerance audit | 811cc4fbe886536b903c92aef5e0086ffcc144a7
  - PHYSSTAT-SVERIF-FIX-R2-3-DOC-AND-SCOPE-AUDIT | Physstats SVERIF fix R2 3: doc, citation and scope audit | 027275a2e2d77d7f3b4e08cb7c94c405aac4164f
