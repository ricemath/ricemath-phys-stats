start: read AGENTS.md, inspect python/pyo3, capi, wheels.yml; then implement items 1-8
plan: reuse gen_capi.functions per capi/src file -> tools/gen_keep.py -> keep.rs; then Cargo/lib.rs/_native.py/sdist script/workflow/gate/docs
done: gen_keep.py, keep.rs, Cargo.toml features, lib.rs pymodule; no shared statics found in pyo3 src. next: release build nm check, _native.py, sdist script
sdist check passes (33s). next: wheels.yml jobs, check_wheels_workflow.py, gate, docs
workflow+checker+rust test edited; next: run cargo test wheels_manylinux, gate step, docs
docs done; running gate
- 2026-12-25T04:54:11Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-ad0b601ede3f416ab41dc7ac1b938233.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyrmathphysstats/_native.py, python/tests/test_threads_four.py, tests/wheels_manylinux.rs.
- 2026-12-25T04:55:12Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-ad0b601ede3f416ab41dc7ac1b938233.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyrmathphysstats/_native.py, python/tests/test_threads_four.py, tests/wheels_manylinux.rs.
